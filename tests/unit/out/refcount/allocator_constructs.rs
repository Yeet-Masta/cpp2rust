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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Key>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_reverse_iterator_Proxy_ {
    #[offset(0)]
    #[byte_size(1)]
    base_: Proxy,
}
impl std_reverse_iterator_Proxy_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = this.const_cast();
        let position: Value<Proxy> = Rc::new(RefCell::new(field!(this, base_).read()));
        Proxy::operator_dec(LvalueRef::bind(position.as_pointer()));
        return LvalueRef::bind(
            ({ Proxy::operator_deref(LvalueRef::bind(position.as_pointer())) }).as_pointer(),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Proxy_pointer {
        let this = this.const_cast();
        let position: Value<Proxy> = Rc::new(RefCell::new(field!(this, base_).read()));
        Proxy::operator_dec(LvalueRef::bind(position.as_pointer()));
        {
            return { Proxy::operator_arrow(LvalueRef::bind(position.as_pointer())) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IteratorTraits for std_reverse_iterator_Proxy_ {
    type DifferenceType = isize;
    type ValueType = Point;
    type Pointer = Proxy_pointer;
    type Reference = LvalueRef<Point>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std_reverse_iterator_Proxy_ {
    fn default() -> Self {
        {
            std_reverse_iterator_Proxy_ {
                base_: <Proxy>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_piecewise_construct_t {}
thread_local!(
    pub static piecewise_construct_0: Value<std_piecewise_construct_t> =
        Rc::new(RefCell::new(<std_piecewise_construct_t>::default()));
);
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
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_ {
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
pub struct std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_ {}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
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
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Vec<i8>>,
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
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<Vec<i8>>,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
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
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_>,
) -> Ptr<i8> {
    let elements = elements.as_pointer();
    return (field!(elements, element).cloned()).clone();
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_>,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_refref__unusable {}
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
impl std_tuple_const_char__ref_arr5arr_ {
    pub fn constructor_2_1(this: Ptr<Self>, values: Ptr<i8>) {
        std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            (values).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_const_char__ref_arr5arr__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_tuple_const_char__ref_arr5arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_,
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i8>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_refref__char_refref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref__char_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_std_basic_string_char__refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Vec<i8>>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_::constructor_2_1(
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
pub struct std_tuple_std_basic_string_char__refref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std_basic_string_char__refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_,
}
impl std_tuple_std_basic_string_char__refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_basic_string_char__refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
pub fn get_6(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_7(t: LvalueRef<std_tuple_const_char__ref_arr5arr_>) -> Ptr<i8> {
    let t = t.as_pointer();
    return { __cpp2rust_element_2(LvalueRef::bind(field_ptr!(t, __elements))) };
}
pub fn get_8(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_9(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i8> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_10(t: LvalueRef<std_tuple_std_basic_string_char__refref_>) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn forward_as_tuple_11(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_12() -> std_tuple__ {
    return <std_tuple__>::default();
}
pub fn forward_as_tuple_13(values: Ptr<i8>) -> std_tuple_const_char__ref_arr5arr_ {
    return {
        let __v: Value<std_tuple_const_char__ref_arr5arr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_const_char__ref_arr5arr_::constructor_2_1(__v.as_pointer(), (values).clone());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_14(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<i8>,
) -> std_tuple_int_refref__char_refref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref__char_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref__char_refref_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_15(values: RvalueRef<Vec<i8>>) -> std_tuple_std_basic_string_char__refref_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_std_basic_string_char__refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_std_basic_string_char__refref_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___ >>, ) { let other = other.const_cast(); Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(  { allocator_traits_allocate_16 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) }   ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > = field!(this , object).cloned() ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , object).cloned() ).is_null() ) {   { allocator_traits_deallocate_17 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , field!(this , object).cloned() , 1_usize , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Counting_std___cpp2rust_list_node_std_basic_string_char___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Counting_std_basic_string_char__ >>, ) { let other = other.const_cast(); Counting_std___cpp2rust_list_node_std_basic_string_char___::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(  { allocator_traits_allocate_18 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) }   ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_list_node_std_basic_string_char__ > = field!(this , object).cloned() ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_list_node_std_basic_string_char__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , object).cloned() ).is_null() ) {   { allocator_traits_deallocate_19 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , field!(this , object).cloned() , 1_usize , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__ {
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Counting_std___cpp2rust_forward_node_int__,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_forward_node_int_>,
}
impl std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__ {
    pub fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Counting_int_>>) {
        let other = other.const_cast();
        Counting_std___cpp2rust_forward_node_int__::constructor_2_1(
            field_ptr!(this, allocator),
            LvalueRef::bind((other).clone()),
        );
        field!(this, object).write({
            allocator_traits_allocate_20(LvalueRef::bind(field_ptr!(this, allocator)), 1_usize)
        });
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let mut released: Ptr<std___cpp2rust_forward_node_int_> = field!(this, object).cloned();
        field!(this, object).write(Ptr::<std___cpp2rust_forward_node_int_>::null());
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, object).cloned()).is_null()) {
            {
                allocator_traits_deallocate_21(
                    LvalueRef::bind(field_ptr!(this, allocator)),
                    field!(this, object).cloned(),
                    1_usize,
                )
            };
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__ >>, ) { let other = other.const_cast(); Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(  { allocator_traits_allocate_22 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) }   ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > = field!(this , object).cloned() ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , object).cloned() ).is_null() ) {   { allocator_traits_deallocate_23 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , field!(this , object).cloned() , 1_usize , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Counting_std___cpp2rust_tree_node_std_basic_string_char___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Counting_std_basic_string_char__ >>, ) { let other = other.const_cast(); Counting_std___cpp2rust_tree_node_std_basic_string_char___::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(  { allocator_traits_allocate_24 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) }   ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > = field!(this , object).cloned() ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , object).cloned() ).is_null() ) {   { allocator_traits_deallocate_25 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , field!(this , object).cloned() , 1_usize , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___
{
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Own_std___cpp2rust_tree_node_std_pair_const_Key__int___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Own_std_pair_const_Key__int__ >>, ) { let other = other.const_cast(); Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(  { allocator_traits_allocate_26 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) }   ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > = field!(this , object).cloned() ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , object).cloned() ).is_null() ) {   { allocator_traits_deallocate_27 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , field!(this , object).cloned() , 1_usize , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___
{
    #[offset(0)]
    #[byte_size(1)]
    pub allocator: Own_std___cpp2rust_hash_node_std_pair_const_Key__int___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<Own_std_pair_const_Key__int__ >>, ) { let other = other.const_cast(); Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::constructor_2_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(  { allocator_traits_allocate_28 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) }   ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > = field!(this , object).cloned() ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , object).cloned() ).is_null() ) {   { allocator_traits_deallocate_29 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , field!(this , object).cloned() , 1_usize , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_
{}
impl std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_ { pub fn start ( mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { ;
;
{ let __p = (((node ).map_non_null(|__p| field_ptr!(__p, __base)) ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_link >(); (__p.clone()).write(<std___cpp2rust_tree_link >::default() ) ;
__p } ;
} pub fn get ( mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> Ptr< (Value<i32>, Value<Vec<i8>>) > { return  field_ptr!(node , value)   ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_ {}
impl std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_ {
    pub fn start(mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>) {
        {
            let __p = (((node).map_non_null(|__p| field_ptr!(__p, __base))).to_any())
                .reinterpret_cast::<std___cpp2rust_list_link>();
            (__p.clone()).write(<std___cpp2rust_list_link>::default());
            __p
        };
    }
    pub fn get(mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>) -> Ptr<Vec<i8>> {
        return field_ref!(node, value).as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_ {}
impl std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_ {
    pub fn start(mut node: Ptr<std___cpp2rust_forward_node_int_>) {
        {
            let __p = (((node).map_non_null(|__p| field_ptr!(__p, __base))).to_any())
                .reinterpret_cast::<std___cpp2rust_forward_link>();
            (__p.clone()).write(<std___cpp2rust_forward_link>::default());
            __p
        };
    }
    pub fn get(mut node: Ptr<std___cpp2rust_forward_node_int_>) -> Ptr<i32> {
        return field_ptr!(node, value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_
{}
impl std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_ { pub fn start ( mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , ) { ;
;
{ let __p = (((node ).map_non_null(|__p| field_ptr!(__p, __base)) ).to_any() ).reinterpret_cast::<std___cpp2rust_hash_link >(); (__p.clone()).write(<std___cpp2rust_hash_link >::default() ) ;
__p } ;
} pub fn get ( mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { return  field_ptr!(node , value)   ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_ {}
impl std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_ {
    pub fn start(mut node: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>) {
        {
            let __p = (((node).map_non_null(|__p| field_ptr!(__p, __base))).to_any())
                .reinterpret_cast::<std___cpp2rust_tree_link>();
            (__p.clone()).write(<std___cpp2rust_tree_link>::default());
            __p
        };
    }
    pub fn get(mut node: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>) -> Ptr<Vec<i8>> {
        return field_ref!(node, value).as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_ {
}
impl std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_ {
    pub fn start(mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>) {
        {
            let __p = (((node).map_non_null(|__p| field_ptr!(__p, __base))).to_any())
                .reinterpret_cast::<std___cpp2rust_tree_link>();
            (__p.clone()).write(<std___cpp2rust_tree_link>::default());
            __p
        };
    }
    pub fn get(
        mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    ) -> Ptr<(Value<Key>, Value<i32>)> {
        return field_ptr!(node, value);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_ {
}
impl std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_ {
    pub fn start(mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>) {
        {
            let __p = (((node).map_non_null(|__p| field_ptr!(__p, __base))).to_any())
                .reinterpret_cast::<std___cpp2rust_hash_link>();
            (__p.clone()).write(<std___cpp2rust_hash_link>::default());
            __p
        };
    }
    pub fn get(
        mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
    ) -> Ptr<(Value<Key>, Value<i32>)> {
        return field_ptr!(node, value);
    }
}
pub fn __cpp2rust_construct_node_30(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( (node ).clone() , ) }   , RvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_31(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_list_node_std_basic_string_char___::construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::get ( (node ).clone() , ) }   , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_32(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i8>,
) {
    let allocator = allocator.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_list_node_std_basic_string_char___::construct_5_class_std_basic_string_char__int_char ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::get ( (node ).clone() , ) }   , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_33(
    allocator: LvalueRef<Counting_std___cpp2rust_forward_node_int__>,
    mut node: Ptr<std___cpp2rust_forward_node_int_>,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_::start(
                (node).clone(),
            )
        };
        {
            Counting_std___cpp2rust_forward_node_int__::construct_5_int_const_int_ref(
                LvalueRef::bind((allocator).clone()),
                {
                    std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_::get(
                        (node).clone(),
                    )
                },
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
pub fn __cpp2rust_construct_node_34(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    args_2: Ptr<i8>,
    args_3: RvalueRef<i32>,
) {
    let allocator = allocator.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_char__ref_arr2arr_int ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( (node ).clone() , ) }   , (args_2 ).clone() , RvalueRef ::bind ( (args_3 ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_35(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut node: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_tree_node_std_basic_string_char___::construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::get ( (node ).clone() , ) }   , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_36(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    args: RvalueRef<Z>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_::start ( (node ).clone() , )
        };
        {
            Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::construct_5_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_::get ( (node ).clone() , ) }   , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_37(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
    args: RvalueRef<Z>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_::start ( (node ).clone() , )
        };
        {
            Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::construct_5_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_::get ( (node ).clone() , ) }   , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_38(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( (node ).clone() , ) }   , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_39(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    args: LvalueRef<Const<(Value<Key>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            let __p = ((node).to_any())
                .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_Key__int__>();
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
}
pub fn __cpp2rust_construct_node_40(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    args: RvalueRef<(Value<Key>, Value<i32>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            let __p = ((node).to_any())
                .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_Key__int__>();
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
}
pub fn __cpp2rust_construct_node_41(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut node: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    args: RvalueRef<Vec<i8>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_tree_node_std_basic_string_char___::construct_5_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::get ( (node ).clone() , ) }   , RvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_42(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    args: LvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( (node ).clone() , ) }   , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_43(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( (node ).clone() , )
        };
        {
            Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind((allocator ).clone()) ,   { std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( (node ).clone() , ) }   , RvalueRef ::bind ( (args ).clone() ) , )
        };
    }
}
pub fn __cpp2rust_construct_node_44(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
    args: LvalueRef<(Value<Key>, Value<i32>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            let __p = ((node).to_any())
                .reinterpret_cast::<std___cpp2rust_hash_node_std_pair_const_Key__int__>();
            std___cpp2rust_hash_node_std_pair_const_Key__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
}
pub fn __cpp2rust_construct_node_45(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
    args: RvalueRef<(Value<Key>, Value<i32>)>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    {
        {
            let __p = ((node).to_any())
                .reinterpret_cast::<std___cpp2rust_hash_node_std_pair_const_Key__int__>();
            std___cpp2rust_hash_node_std_pair_const_Key__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
}
pub fn __cpp2rust_construct_node_46(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<i32>,
) {
    let allocator = allocator.as_pointer();
    let key = key.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( (node ).clone() , )
        };
        {
            temporary!(__tmp_0: Value<std_tuple_int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<std_tuple__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (allocator).clone();
                let _p: Ptr<(Value<i32>, Value<Vec<i8>>)> = {
                    std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( (node ).clone() , )
                };
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        forward_as_tuple_11(RvalueRef::bind((key).clone()))
                    }))
                );
                temporary!(__tmp_1 = Rc::new(RefCell::new({ forward_as_tuple_12() })));
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple__ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( piecewise_construct_0.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , RvalueRef ::bind ( __tmp_1.as_pointer() ) , )
            }
        };
    }
}
pub fn __cpp2rust_construct_node_47(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<i32>,
    args: Ptr<i8>,
) {
    let allocator = allocator.as_pointer();
    let key = key.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( (node ).clone() , )
        };
        {
            temporary!(__tmp_2: Value<std_tuple_int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std_tuple_const_char__ref_arr5arr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (allocator).clone();
                let _p: Ptr<(Value<i32>, Value<Vec<i8>>)> = {
                    std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( (node ).clone() , )
                };
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        forward_as_tuple_11(RvalueRef::bind((key).clone()))
                    }))
                );
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new({ forward_as_tuple_13((args).clone(),) }))
                );
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_const_char__ref_arr5arr_ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( piecewise_construct_0.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , )
            }
        };
    }
}
pub fn __cpp2rust_construct_node_48(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<i32>,
    args_4: RvalueRef<i32>,
    args_5: RvalueRef<i8>,
) {
    let allocator = allocator.as_pointer();
    let key = key.as_pointer();
    let args_4 = args_4.as_pointer();
    let args_5 = args_5.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( (node ).clone() , )
        };
        {
            temporary!(__tmp_4: Value<std_tuple_int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<std_tuple_int_refref__char_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (allocator).clone();
                let _p: Ptr<(Value<i32>, Value<Vec<i8>>)> = {
                    std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( (node ).clone() , )
                };
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        forward_as_tuple_11(RvalueRef::bind((key).clone()))
                    }))
                );
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new({
                        forward_as_tuple_14(
                            RvalueRef::bind((args_4).clone()),
                            RvalueRef::bind((args_5).clone()),
                        )
                    }))
                );
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( piecewise_construct_0.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , )
            }
        };
    }
}
pub fn __cpp2rust_construct_node_49(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<Vec<i8>>,
) {
    let allocator = allocator.as_pointer();
    let key = key.as_pointer();
    {
        {
            std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( (node ).clone() , )
        };
        {
            temporary!(__tmp_6: Value<std_tuple_std_basic_string_char__refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<std_tuple__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (allocator).clone();
                let _p: Ptr<(Value<Vec<i8>>, Value<i32>)> = {
                    std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( (node ).clone() , )
                };
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
                        forward_as_tuple_15(RvalueRef::bind((key).clone()))
                    }))
                );
                temporary!(__tmp_7 = Rc::new(RefCell::new({ forward_as_tuple_12() })));
                Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_class_std_basic_string_char__refref__class_std_tuple__ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( piecewise_construct_0.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , )
            }
        };
    }
}
pub fn __cpp2rust_new_node_50(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_46(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    { *args_1.upgrade().deref() },
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_51(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: Ptr<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_47(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    { *args_1.upgrade().deref() },
                    RvalueRef::bind((args_2).clone()),
                    (args_3).clone(),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_52(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_30(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_53(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_48(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    { *args_1.upgrade().deref() },
                    RvalueRef::bind((args_2).clone()),
                    RvalueRef::bind((args_3).clone()),
                    RvalueRef::bind((args_4).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_54(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_31(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_55(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i8>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_32(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_56(
    allocator: LvalueRef<Const<Counting_int_>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_33(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__::release(
                LvalueRef::bind(allocation.as_pointer()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_57(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_49(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    { *args_1.upgrade().deref() },
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_58(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args_1: Ptr<i8>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_34(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    (args_1).clone(),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_59(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_35(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_60(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<Z>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_36(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_61(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<Z>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_37(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_62(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_63(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_64(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_38(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_65(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: LvalueRef<Const<(Value<Key>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_39(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_66(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<(Value<Key>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_40(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_67(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_68(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_69(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_41(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_70(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args: LvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_42(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_71(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_43(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_72(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: LvalueRef<(Value<Key>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_44(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_73(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<(Value<Key>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                __cpp2rust_construct_node_45(
                    LvalueRef::bind(field_ptr!(allocation.as_pointer(), allocator)),
                    { (*allocation.borrow()).object.clone() },
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return {
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_74(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::constructor_2_1(LvalueRef::bind((allocator ).clone() )));
            {
                {
                    Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::destroy_6_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(rebound .as_pointer() ) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( (object ).clone() , ) }   , )
                };
            }
            ({
                allocator_traits_deallocate_17(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_75(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    mut object: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Counting_std___cpp2rust_list_node_std_basic_string_char___::constructor_2_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            {
                {
                    Counting_std___cpp2rust_list_node_std_basic_string_char___::destroy_6_class_std_basic_string_char_ ( LvalueRef::bind(rebound .as_pointer() ) ,   { std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::get ( (object ).clone() , ) }   , )
                };
            }
            ({
                allocator_traits_deallocate_19(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_76(
    allocator: LvalueRef<Const<Counting_int_>>,
    mut object: Ptr<std___cpp2rust_forward_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Counting_std___cpp2rust_forward_node_int__::constructor_2_1(LvalueRef::bind(
                    (allocator).clone()
                ))
            );
            {
                {
                    Counting_std___cpp2rust_forward_node_int__::destroy_6_int(
                        LvalueRef::bind(rebound.as_pointer()),
                        {
                            std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_::get(
                                (object).clone(),
                            )
                        },
                    )
                };
            }
            ({
                allocator_traits_deallocate_21(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_77(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::constructor_2_1(LvalueRef::bind((allocator ).clone() )));
            {
                {
                    Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::destroy_6_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(rebound .as_pointer() ) ,   { std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( (object ).clone() , ) }   , )
                };
            }
            ({
                allocator_traits_deallocate_23(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_78(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Counting_std___cpp2rust_tree_node_std_basic_string_char___::constructor_2_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            {
                {
                    Counting_std___cpp2rust_tree_node_std_basic_string_char___::destroy_6_class_std_basic_string_char_ ( LvalueRef::bind(rebound .as_pointer() ) ,   { std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::get ( (object ).clone() , ) }   , )
                };
            }
            ({
                allocator_traits_deallocate_25(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_79(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::constructor_2_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            {}
            ({
                allocator_traits_deallocate_27(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_80(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::constructor_2_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            {}
            ({
                allocator_traits_deallocate_29(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_81(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_82(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) -> Counting_std_pair_const_int__std_basic_string_char___ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<Counting_std_pair_const_int__std_basic_string_char___> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Counting_std_pair_const_int__std_basic_string_char___  as AllocatorTraits>::select_on_container_copy_construction( __v.as_pointer() , ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_83(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) -> Own_std_pair_const_Key__int__ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<Own_std_pair_const_Key__int__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Own_std_pair_const_Key__int__  as AllocatorTraits>::select_on_container_copy_construction( __v.as_pointer() , ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_84(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_85(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
) -> Counting_std_basic_string_char__ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<Counting_std_basic_string_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Counting_std_basic_string_char__  as AllocatorTraits>::select_on_container_copy_construction( __v.as_pointer() , ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_86(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) -> Counting_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<Counting_std_pair_const_std_basic_string_char___int__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Counting_std_pair_const_std_basic_string_char___int__  as AllocatorTraits>::select_on_container_copy_construction( __v.as_pointer() , ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_87(
    a: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    b: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_88(
    a: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    b: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_89(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_90(
    a: LvalueRef<Const<Counting_std_basic_string_char__>>,
    b: LvalueRef<Const<Counting_std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_91(
    a: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    b: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_92(
    a: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    b: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_87(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_93(
    a: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    b: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_88(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_94(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_95(
    a: LvalueRef<Const<Counting_std_basic_string_char__>>,
    b: LvalueRef<Const<Counting_std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_90(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_96(
    a: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    b: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_91(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_97(
    allocator: LvalueRef<Counting_std_pair_const_int__std_basic_string_char___>,
    other: LvalueRef<Counting_std_pair_const_int__std_basic_string_char___>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_98(
    allocator: LvalueRef<Own_std_pair_const_Key__int__>,
    other: LvalueRef<Own_std_pair_const_Key__int__>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_99(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_100(
    allocator: LvalueRef<Counting_std_basic_string_char__>,
    other: LvalueRef<Counting_std_basic_string_char__>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_101(
    allocator: LvalueRef<Counting_std_pair_const_std_basic_string_char___int__>,
    other: LvalueRef<Counting_std_pair_const_std_basic_string_char___int__>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_102(
    allocator: LvalueRef<Counting_std_pair_const_int__std_basic_string_char___>,
    other: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_103(
    allocator: LvalueRef<Own_std_pair_const_Key__int__>,
    other: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_104(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_105(
    allocator: LvalueRef<Counting_std_basic_string_char__>,
    other: LvalueRef<Const<Counting_std_basic_string_char__>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_106(
    allocator: LvalueRef<Counting_std_pair_const_std_basic_string_char___int__>,
    other: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char__ {}
impl std_equal_to_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_Key_ {}
impl std_equal_to_Key_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Key>>,
        b: LvalueRef<Const<Key>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { Key::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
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
pub struct std_less_Key_ {}
impl std_less_Key_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Key>>,
        b: LvalueRef<Const<Key>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { Key::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__ {}
impl std___cpp2rust_key_of_set_std_basic_string_char__ {
    pub fn key(value: LvalueRef<Const<Vec<i8>>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_Key__int_ {}
impl std___cpp2rust_key_of_map_Key__int_ {
    pub fn key(value: LvalueRef<Const<(Value<Key>, Value<i32>)>>) -> LvalueRef<Const<Key>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<Counting_std_pair_const_int__std_basic_string_char___>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<Counting_std_pair_const_int__std_basic_string_char___>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< Counting_std_pair_const_int__std_basic_string_char___ > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_74 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} field!(this , __allocator_).cloned() .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() , __allocator_ : Ptr::<Counting_std_pair_const_int__std_basic_string_char___>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<Counting_std_pair_const_std_basic_string_char___int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<Counting_std_pair_const_std_basic_string_char___int__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< Counting_std_pair_const_std_basic_string_char___int__ > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_77 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} field!(this , __allocator_).cloned() .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() , __allocator_ : Ptr::<Counting_std_pair_const_std_basic_string_char___int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<Counting_std_basic_string_char__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<Counting_std_basic_string_char__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< Counting_std_basic_string_char__ > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_78 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} field!(this , __allocator_).cloned() .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() , __allocator_ : Ptr::<Counting_std_basic_string_char__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<Own_std_pair_const_Key__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<Own_std_pair_const_Key__int__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< Own_std_pair_const_Key__int__ > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_79 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} field!(this , __allocator_).cloned() .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>::null() , __allocator_ : Ptr::<Own_std_pair_const_Key__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<Own_std_pair_const_Key__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<Own_std_pair_const_Key__int__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< Own_std_pair_const_Key__int__ > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_80 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} field!(this , __allocator_).cloned() .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>::null() , __allocator_ : Ptr::<Own_std_pair_const_Key__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_81 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        {
            std___cpp2rust_forward_link {
                next: Ptr::<std___cpp2rust_forward_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_forward_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_forward_link,
    #[offset(8)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_forward_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned())
                .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_int_>(
                    offset_of_field!(std___cpp2rust_forward_node_int_, __base)
                )),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_forward_iterator_int__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_forward_list_int__Counting_int__ {
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_forward_link>,
    #[offset(8)]
    #[byte_size(1)]
    allocator_: Counting_int_,
}
impl std_forward_list_int__Counting_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<Counting_int_>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        field!(this, allocator_).write(allocator.read());
        {
            temporary!(__tmp_8: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_forward_list_int__Counting_int__::insert_after_40_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_8 = Rc::new(RefCell::new({
                                    std_forward_list_int__Counting_int__::before_begin_19(
                                        LvalueRef::bind(this.clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*values.upgrade().deref()).begin() },
                    { (*values.upgrade().deref()).end() },
                )
            }
        };
    }
    pub fn before_begin_19(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, head_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                Ptr::<std___cpp2rust_forward_link>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn front_30(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, head_).cloned(), next).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                    std___cpp2rust_forward_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_forward_list_int__Counting_int__::__delete(LvalueRef::bind(this.clone()), {
                std_forward_list_int__Counting_int__::__unlink_after(field!(this, head_).cloned())
            })
        };
    }
    pub fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        'loop_: while { field!(first.__link_, next).cloned() } != { (last.__link_).clone() } {
            {
                std_forward_list_int__Counting_int__::__delete(LvalueRef::bind(this.clone()), {
                    std_forward_list_int__Counting_int__::__unlink_after((first.__link_).clone())
                })
            };
        }
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (last.__link_).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_9: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_forward_list_int__Counting_int__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_9 = Rc::new(RefCell::new({
                                    std_forward_list_int__Counting_int__::before_begin_19(
                                        LvalueRef::bind(this.clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_10 = Rc::new(RefCell::new({
                                    std_forward_list_int__Counting_int__::end_25(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            }
        };
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_forward_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_76(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __link(
        mut before: Ptr<std___cpp2rust_forward_link>,
        mut link: Ptr<std___cpp2rust_forward_link>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        field!(link, next).write(field!(before, next).cloned());
        field!(before, next).write((link).clone());
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink_after(
        mut before: Ptr<std___cpp2rust_forward_link>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let mut link: Ptr<std___cpp2rust_forward_link> = field!(before, next).cloned();
        field!(before, next).write(field!(link, next).cloned());
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                std___cpp2rust_forward_node_int_,
                __base
            ))
        });
    }
    pub fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2((position.__link_).clone())
        );
        'loop_: while { (first).clone() } != { (last).clone() } {
            MoveAssignable::move_assign(
                (inserted.as_pointer()).bind_lvalue(),
                ((Rc::new(RefCell::new({
                    std_forward_list_int__Counting_int__::__link(
                        { (*inserted.borrow()).__link_.clone() },
                        ({
                            std_forward_list_int__Counting_int__::__new_65_const_int_ref(
                                LvalueRef::bind(this.clone()),
                                LvalueRef::bind((first).clone()),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                })))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
            first.prefix_inc();
        }
        return (*inserted.borrow()).clone();
    }
    fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_56(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_forward_list_int__Counting_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_forward_list_int__Counting_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, head_).cloned().delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: Counting_std_basic_string_char__,
}
impl std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<Vec<i8>>>,
        allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(allocator.read());
        {
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        {
            temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_basic_string_char___Counting_std_basic_string_char___::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(  { std_list_std_basic_string_char___Counting_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , )
            }
        };
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn back_38(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field_ref!(
                (field!(field!(this, end_).cloned(), previous).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__delete(
                LvalueRef::bind(this.clone()),
                {
                    std_list_std_basic_string_char___Counting_std_basic_string_char___::__unlink(
                        LvalueRef::bind(this.clone()),
                        field!(field!(this, end_).cloned(), next).cloned(),
                    )
                },
            )
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_std_basic_string_char___Counting_std_basic_string_char___::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                            offset_of_field!(
                                std___cpp2rust_list_node_std_basic_string_char__,
                                __base
                            ),
                        )
                    }),
                )
            };
            link = (next).clone();
        }
        ({
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    fn __delete(
        this: LvalueRef<Self>,
        mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_75(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(offset_of_field!(
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ))
        });
    }
    pub fn emplace_back_46_int_char(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        {
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , field!(this , end_).cloned() , (  { std_list_std_basic_string_char___Counting_std_basic_string_char___::__new_75_int_char ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        };
        return LvalueRef::bind(
            ({
                std_list_std_basic_string_char___Counting_std_basic_string_char___::back_38(
                    LvalueRef::bind(this.clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_52_const_class_std_basic_string_char__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut first: Ptr<Vec<i8>>,
        mut last: Ptr<Vec<i8>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_list_std_basic_string_char___Counting_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_basic_string_char___Counting_std_basic_string_char___::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            };
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_54(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_int_char(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i8>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return {
            __cpp2rust_new_node_55(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        };
    }
}
impl Destructible for std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_std_basic_string_char___Counting_std_basic_string_char___::clear(
                LvalueRef::bind(this.clone()),
            )
        };
        field!(this, end_).cloned().delete();
    }
}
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<i32>, Value<Vec<i8>>),
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Key>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Key>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<Key>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(args.read());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
pub fn __cpp2rust_tree_next_108(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_109(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_110(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_111(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_110((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_112(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_110((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_113(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_111((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_112((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_112((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_111((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<i32>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<i32>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (field!(this, __link_).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        return field_ref!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base),
                )
            }),
            value
        )
        .as_pointer();
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Key>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Key>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Key>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_108(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_114(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_115(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_116(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_117(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: Counting_std_pair_const_int__std_basic_string_char___,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(<Counting_std_pair_const_int__std_basic_string_char___ >::default() );   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(  { __cpp2rust_copied_82 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   );   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(field!(other, allocator_).read() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_74 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_87 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_114 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_109 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_113 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_14: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_14,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_14.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_50 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr5arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) }   ;
} fn __new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_int_int_char ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, args_3: RvalueRef<i8 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); return   { __cpp2rust_new_node_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_64 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_102 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_92 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_97 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_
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
    allocator_: Counting_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(<Counting_std_basic_string_char__ >::default() );   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::insert_43_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(  { __cpp2rust_copied_85 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   );   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(field!(other, allocator_).read() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , value: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_15: Value<(Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_15,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_15.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_78 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_90 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_16 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_117 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__new_77_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_109 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_113 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); { return { temporary!(__tmp_17: Value<(Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_17,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_17.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ref!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} first . prefix_inc () ;
} } fn __new_77_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_59 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_69 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_105 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_95 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_100 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_Key_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: Own_std_pair_const_Key__int__,
}
impl std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_Key_ >::default() ); field!(this, allocator_).write(<Own_std_pair_const_Key__int__ >::default() );   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(  { __cpp2rust_copied_83 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   );   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(field!(other, allocator_).read() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__lower_bound_81_struct_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_79 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_88 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_18 = Rc::new(RefCell::new(  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_115 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_18.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Key >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_109 ( (parent ).clone() , ) }   ;
} return if   { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_113 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ =   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_20: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_20,   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_20.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__new_77_const_struct_std_pair_const_struct_Key__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Key__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_39_struct_Z_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>, Value<bool>) > , value: RvalueRef<Z >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() ,   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_Z ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
return ;
;
} fn __new_77_struct_Z ( this: LvalueRef<Const<Self>> , args: RvalueRef<Z >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_60 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_struct_Key__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Key>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_65 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_Key__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Key>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_66 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_103 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_93 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_98 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_84 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_81 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_89 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_21 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_116 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_21.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_22: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_109 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_113 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_23: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_23,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_23.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { __cpp2rust_new_node_62 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_63 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_67 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_68 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_104 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_94 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_99 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char_____value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char_____value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ , }
impl std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_25: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_24: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(( *( *temporary!(__tmp_25,   { std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_25.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn emplace_8_int_const_char__ref_arr5arr_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, value : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::__try_emplace_18_int_const_char__ref_arr5arr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , (value ).clone() , ) }   ;
return ;
;
} pub fn try_emplace_11_int_char ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i8 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer();   { std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::__try_emplace_18_int_int_char ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
return ;
;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::__try_emplace_18_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_26: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_26 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_26.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} fn __try_emplace_18_int_const_char__ref_arr5arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_27: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_27 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr5arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} fn __try_emplace_18_int_int_char ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i8 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_28: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_28 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_int_int_char ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_28.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int____value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_Key_,
}
impl std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ , }
impl std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_5(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_30: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( *( *temporary!(__tmp_30,   { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_30.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn emplace_9_long_int_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i64>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        {
            temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_31 = Rc::new(RefCell::new((key.read()) as i32)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( __tmp_31.as_pointer() ) , RvalueRef ::bind ( (value ).clone() ) , )
            }
        };
        return;
    }
    pub fn emplace_9_char_int_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i8>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        {
            temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_32 = Rc::new(RefCell::new((key.read()) as i32)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( __tmp_32.as_pointer() ) , RvalueRef ::bind ( (value ).clone() ) , )
            }
        };
        return;
    }
    pub fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        {
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        };
        return;
    }
    fn __try_emplace_18_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = {
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        };
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_33: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_33 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
        return;
    }
    fn __try_emplace_18_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = {
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        };
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_34: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_34 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ , }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<Vec<i8>> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<(Value<Key>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Key>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: (Value<Key>, Value<i32>),
}
pub fn __cpp2rust_next_bucket_count_118(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_119.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_120.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_120.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = (  * this .upgrade().deref()   ).clone() ;
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_>
    {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ = (  * this .upgrade().deref()   ).clone() ;
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Key>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Key>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_ne_121(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_122(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_123(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Key>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Key>, Value<i32>);
    type Pointer = Ptr<(Value<Key>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Key>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_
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
    hash_: std_hash_std_basic_string_char__,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: Counting_std_pair_const_std_basic_string_char___int__,
}
impl std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(allocator.read() );   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(  { __cpp2rust_copied_86 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   );   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(field!(other, allocator_).read() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn erase_51 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_hash_link > = field!(position . __link_ , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) }   , ) }   ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_52 ( this: LvalueRef<Self> , first : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ , last : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while   { operator_ne_121 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { { temporary!(__tmp_36: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_35: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_35, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__tmp_35.as_pointer(), LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::erase_51 ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , ) }   ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut old_size : usize = field!(this , size_).read() ;
;
;
object!(range,  (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>)  , |range| ( { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::equal_range_64 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::erase_52 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ( *range.borrow()  ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ( *range.borrow()  ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   ;
return ( old_size ) . wrapping_sub ( field!(this , size_).read() ) ;
} pub fn equal_range_64 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash( &(*key.upgrade().deref())  )  } , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__after_equal_92_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  ))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.as_pointer(); let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
'loop_: while  { field!(previous , next).cloned()  } != { (link ).clone() }  { previous = field!(previous , next).cloned() ;
} let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) }   } else { bucket } ;
;
;
if   next_bucket != bucket   { elem!(field!(this , buckets_).cloned() , next_bucket ) .write( (previous ).clone() ) ;
} if (  { (previous ).clone() } == {   elem!(field!(this , buckets_).cloned() , bucket ) .read()    }  ) && (   ( ( next ).is_null() ) || (   next_bucket != bucket   )   ) { elem!(field!(this , buckets_).cloned() , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_77 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_91 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_37: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_37 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_122 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_37.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_118 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.as_pointer(); let mut code : usize = StringHash::hash( &(*(  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().upgrade().deref())  ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn emplace_49_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , args_0 : Ptr< i8 > , args_1: RvalueRef<i32 >, ) { let this = this.as_pointer(); let args_1 = args_1.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_const_char__ref_arr2arr_int ( LvalueRef::bind(this.clone()) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   , ) }   ;
return ;
;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_57 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_char__ref_arr2arr_int ( this: LvalueRef<Const<Self>> , args_0 : Ptr< i8 > , args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_58 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_70 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_71 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>::null() ;
} fn __after_equal_92_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { link = field!(link , next).cloned() ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_106 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_96 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_101 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_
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
    hash_: KeyHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_Key_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: Own_std_pair_const_Key__int__,
}
impl std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<KeyHash >>, equal: LvalueRef<Const<std_equal_to_Key_ >>, allocator: LvalueRef<Const<Own_std_pair_const_Key__int__ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(allocator.read() );   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(  { __cpp2rust_copied_83 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   );   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(field!(other, allocator_).read() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_80 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_88 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_38: Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_38 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_123 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_38.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Key >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_118 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { KeyHash :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > =   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__find_91_struct_Key ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > =   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_std_pair_const_struct_Key__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn insert_43_struct_Z_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>, Value<bool>) > , value: RvalueRef<Z >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() ,   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_Z ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
return ;
;
} fn __new_77_struct_Z ( this: LvalueRef<Const<Self>> , args: RvalueRef<Z >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_61 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_Key__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Key>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_72 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_struct_Key__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Key>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_73 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_Key__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_Key__int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_Key_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_Key__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_103 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_93 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_98 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_119: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_120: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ , }
impl std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_39: Value<std_hash_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_40: Value<std_equal_to_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_41: Value<Counting_std_pair_const_std_basic_string_char___int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(<Counting_std_pair_const_std_basic_string_char___int__ >::default() ))) )) } ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = StringHash::hash( &(*key.upgrade().deref())  ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ( node ).is_null() { { temporary!(__tmp_42: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node =   { temporary!(__tmp_42 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   } ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ , }
impl std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            temporary!(__tmp_43: Value<KeyHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<std_equal_to_Key_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_45: Value<Own_std_pair_const_Key__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(<KeyHash >::default() ))) ), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(<std_equal_to_Key_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(<Own_std_pair_const_Key__int__ >::default() ))) ))
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
thread_local!(
    pub static made_124: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static gone_125: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std_pair_const_int__std_basic_string_char___ {}
impl Counting_std_pair_const_int__std_basic_string_char___ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_46: Value<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<i32>, Value<Vec<i8>>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_46 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_47: Value<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<i32>, Value<Vec<i8>>)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_47 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std_basic_string_char__ {}
impl Counting_std_basic_string_char__ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_48: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_48 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_49: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<Vec<i8>> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_49 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std_pair_const_std_basic_string_char___int__ {}
impl Counting_std_pair_const_std_basic_string_char___int__ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_50: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<Vec<i8>>, Value<i32>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_50 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_51: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<Vec<i8>>, Value<i32>)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_51 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
impl Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    ) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____ {}
impl Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_52: Value<CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > as Cpp17Allocator>::allocate((temporary!(__tmp_52 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  n  )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_53: Value<CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > as Cpp17Allocator>::deallocate((temporary!(__tmp_53 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  (p ).clone() ,  n  )
        };
    }
    pub fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple__(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_int_refref_>,
        args_3: RvalueRef<std_tuple__>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
            {
                pair_construct_126(
                    __p.clone(),
                    { *args_1.upgrade().deref() },
                    {
                        let __v: Value<std_tuple_int_refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_int_refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_2).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { *args_3.upgrade().deref() },
                )
            };
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_const_char__ref_arr5arr_(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_int_refref_>,
        args_3: RvalueRef<std_tuple_const_char__ref_arr5arr_>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
            {
                pair_construct_127(
                    __p.clone(),
                    { *args_1.upgrade().deref() },
                    {
                        let __v: Value<std_tuple_int_refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_int_refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_2).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*args_3.upgrade().deref()).clone() },
                )
            };
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____struct_std_pair_const_int__class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
        args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
            move_keyed_pair(__p.clone(), ((args).clone()).bind_rvalue());
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_int_refref_>,
        args_3: RvalueRef<std_tuple_int_refref__char_refref_>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
            {
                pair_construct_128(
                    __p.clone(),
                    { *args_1.upgrade().deref() },
                    {
                        let __v: Value<std_tuple_int_refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_int_refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_2).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std_tuple_int_refref__char_refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_int_refref__char_refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_3).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_pair_const_int__class_std_basic_string_char____ref(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
        args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
            Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
            __p
        };
    }
    pub fn destroy_6_struct_std_pair_const_int__class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    ) {
        let this = this.as_pointer();
        (*gone_125.with(Value::clone).borrow_mut()).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue((p).clone()));
    }
}
impl Counting_std___cpp2rust_list_node_std_basic_string_char___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<Counting_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std___cpp2rust_list_node_std_basic_string_char___ {}
impl Counting_std___cpp2rust_list_node_std_basic_string_char___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_54: Value<CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__ > as Cpp17Allocator>::allocate((temporary!(__tmp_54 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  n  )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_55: Value<CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_55 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  (p ).clone() ,  n  )
        };
    }
    pub fn construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        mut p: Ptr<Vec<i8>>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(32usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        };
    }
    pub fn construct_5_class_std_basic_string_char__int_char(
        this: LvalueRef<Self>,
        mut p: Ptr<Vec<i8>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i8>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(32usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(
                vec![args_2.read(); ((args_1.read()) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        };
    }
    pub fn destroy_6_class_std_basic_string_char_(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        (*gone_125.with(Value::clone).borrow_mut()).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue((p).clone()));
    }
}
impl Counting_std___cpp2rust_forward_node_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, _a0: LvalueRef<Const<Counting_int_>>) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std___cpp2rust_forward_node_int__ {}
impl Counting_std___cpp2rust_forward_node_int__ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_56: Value<CxxAllocator<std___cpp2rust_forward_node_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_forward_node_int_> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_56 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_forward_node_int_>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_57: Value<CxxAllocator<std___cpp2rust_forward_node_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_forward_node_int_> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_57 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
    pub fn construct_5_int_const_int_ref(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(::std::mem::size_of::<i32>() <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    pub fn destroy_6_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        (*gone_125.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    ) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___ {}
impl Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_58: Value<CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > as Cpp17Allocator>::allocate((temporary!(__tmp_58 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  n  )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_59: Value<CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_59 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  (p ).clone() ,  n  )
        };
    }
    pub fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_class_std_basic_string_char__refref__class_std_tuple__(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_std_basic_string_char__refref_>,
        args_3: RvalueRef<std_tuple__>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
            {
                pair_construct_129(
                    __p.clone(),
                    { *args_1.upgrade().deref() },
                    {
                        let __v: Value<std_tuple_std_basic_string_char__refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_std_basic_string_char__refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_2).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { *args_3.upgrade().deref() },
                )
            };
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_char__ref_arr2arr_int(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        args_1: Ptr<i8>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let args_2 = args_2.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new({
                    let mut __bytes = (args_1).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                })),
                Rc::new(RefCell::new(args_2.read())),
            ));
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int__ref(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        args: LvalueRef<(Value<Vec<i8>>, Value<i32>)>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
            Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
            __p
        };
    }
    pub fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int_(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(40usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
            move_keyed_pair(__p.clone(), ((args).clone()).bind_rvalue());
            __p
        };
    }
    pub fn destroy_6_struct_std_pair_const_class_std_basic_string_char___int_(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
    ) {
        let this = this.as_pointer();
        (*gone_125.with(Value::clone).borrow_mut()).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue((p).clone()));
    }
}
impl Counting_std___cpp2rust_tree_node_std_basic_string_char___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<Counting_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Counting_std___cpp2rust_tree_node_std_basic_string_char___ {}
impl Counting_std___cpp2rust_tree_node_std_basic_string_char___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_60: Value<CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__ > as Cpp17Allocator>::allocate((temporary!(__tmp_60 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  n  )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_61: Value<CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_61 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  (p ).clone() ,  n  )
        };
    }
    pub fn construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        mut p: Ptr<Vec<i8>>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(32usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        };
    }
    pub fn construct_5_class_std_basic_string_char__class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: Ptr<Vec<i8>>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        (*made_124.with(Value::clone).borrow_mut()).prefix_inc();
        const _: () = assert!(32usize <= 40_usize, "sizeof(U) <= 40");;
        {
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
    }
    pub fn destroy_6_class_std_basic_string_char_(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        (*gone_125.with(Value::clone).borrow_mut()).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue((p).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub key: i32,
}
impl Key {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, r: LvalueRef<Const<Key>>) -> bool {
        let this = this.const_cast();
        let r = r.const_cast();
        return { field!(this, key).read() } < { field!(r, key).read() };
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, r: LvalueRef<Const<Key>>) -> bool {
        let this = this.const_cast();
        let r = r.const_cast();
        return { field!(this, key).read() } == { field!(r, key).read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct KeyHash {}
impl KeyHash {
    pub fn operator_call(this: LvalueRef<Const<Self>>, k: LvalueRef<Const<Key>>) -> usize {
        let this = this.const_cast();
        let k = k.const_cast();
        return field!(k, key).read() as usize;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Z {
    #[offset(0)]
    pub z: i32,
}
impl Z {
    pub fn to_ValueKey_Valuei32(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<(Value<Key>, Value<i32>)>,
    ) {
        let this = this.const_cast();
        __return.write((
            Rc::new(RefCell::new(Key {
                key: field!(this, z).read(),
            })),
            Rc::new(RefCell::new(0)),
        ));
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Own_std_pair_const_Key__int__ {}
impl Own_std_pair_const_Key__int__ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<(Value<Key>, Value<i32>)> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_62: Value<CxxAllocator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<Key>, Value<i32>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_62 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<(Value<Key>, Value<i32>)>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_63: Value<CxxAllocator<(Value<Key>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<Key>, Value<i32>)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_63 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
impl Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ {
    pub fn constructor_2_1(this: Ptr<Self>, _a0: LvalueRef<Const<Own_std_pair_const_Key__int__>>) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ {}
impl Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_64: Value<CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__ > as Cpp17Allocator>::allocate((temporary!(__tmp_64 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  n  )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_65: Value<CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_65 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  (p ).clone() ,  n  )
        };
    }
    pub fn construct_5_struct_std_pair_const_struct_Key__int_(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Key>, Value<i32>)>,
        z: LvalueRef<Const<Z>>,
    ) {
        let this = this.as_pointer();
        let z = z.const_cast();
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Key>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(Key {
                    key: (field!(z, z).read() + 1),
                })),
                Rc::new(RefCell::new(0)),
            ));
            __p
        };
    }
}
impl Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ {
    pub fn constructor_2_1(this: Ptr<Self>, _a0: LvalueRef<Const<Own_std_pair_const_Key__int__>>) {
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ {}
impl Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_66: Value<CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__ > as Cpp17Allocator>::allocate((temporary!(__tmp_66 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  n  )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
        mut n: usize,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_67: Value<CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_67 = Rc::new(RefCell::new(CxxAllocator::zero_init() )))).bind_lvalue(),  (p ).clone() ,  n  )
        };
    }
    pub fn construct_5_struct_std_pair_const_struct_Key__int_(
        this: LvalueRef<Self>,
        mut p: Ptr<(Value<Key>, Value<i32>)>,
        z: LvalueRef<Const<Z>>,
    ) {
        let this = this.as_pointer();
        let z = z.const_cast();
        {
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Key>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(Key {
                    key: (field!(z, z).read() + 1),
                })),
                Rc::new(RefCell::new(0)),
            ));
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Point {
    #[offset(0)]
    pub m: i32,
}
thread_local!(
    pub static point_130: Value<Point> = Rc::new(RefCell::new(Point { m: 7 }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Proxy_pointer {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Point>,
}
impl Proxy_pointer {
    pub fn constructor_1(this: Ptr<Self>, v: LvalueRef<Point>) {
        let v = v.as_pointer();
        field!(this, value).write((v).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Point> {
        let this = this.const_cast();
        return (field!(this, value).cloned()).clone();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Proxy {}
impl Proxy {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = this.const_cast();
        return LvalueRef::bind(point_130.with(|v| v.as_pointer()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Proxy_pointer {
        let this = this.const_cast();
        return {
            let __v: Value<Proxy_pointer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Proxy_pointer::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(point_130.with(|v| v.as_pointer())),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_dec(this: LvalueRef<Self>) -> LvalueRef<Proxy> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for Proxy {
    type DifferenceType = isize;
    type ValueType = Point;
    type Pointer = Proxy_pointer;
    type Reference = LvalueRef<Point>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(m, std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::constructor_1());
        {
            temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match ((  { temporary!(__tmp_69 = Rc::new(RefCell::new(3 ))); std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_69.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_68,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"three" ) ).to_c_bytes(); __tmp_68.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));} } }
        };
        {
            temporary!(__tmp_70: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    temporary!(__tmp_70 = Rc::new(RefCell::new(4)));
                    std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::emplace_8_int_const_char__ref_arr5arr_0 ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_70.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"four" ) , )
                };
            }
        };
        {
            temporary!(__tmp_71: Value<(Value<i32>, Value<Vec<i8>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    temporary!(
                        __tmp_71 = Rc::new(RefCell::new((
                            Rc::new(RefCell::new(5)),
                            Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"five")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )))
                    );
                    std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_71.as_pointer() ) , )
                };
            }
        };
        {
            temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    temporary!(__tmp_72 = Rc::new(RefCell::new(6)));
                    temporary!(__tmp_73 = Rc::new(RefCell::new(3)));
                    temporary!(__tmp_74 = Rc::new(RefCell::new('x' as i8)));
                    std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::try_emplace_11_int_char ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_72.as_pointer() ) , RvalueRef ::bind ( __tmp_73.as_pointer() ) , RvalueRef ::bind ( __tmp_74.as_pointer() ) , )
                };
            }
        };
        {
            let __begin1: Value<
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            > = Rc::new(RefCell::new({
                std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }));
            let __end1: Value<
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            > = Rc::new(RefCell::new({
                std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }));
            'loop_: while {
                operator_ne_114(
                    LvalueRef::bind(__begin1.as_pointer()),
                    LvalueRef::bind(__end1.as_pointer()),
                )
            } {
                'for_body: {
                    let e : Ptr< (Value<i32>, Value<Vec<i8>>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                    printf!(b"%d %s ", *(*e.upgrade().deref()).0.borrow(), {
                        (*e.upgrade().deref()).1.decay()
                    });
                }
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
            }
        }
        printf!(
            b"%d %d\n",
            made_124.with(|rc| *rc.borrow()),
            gone_125.with(|rc| *rc.borrow())
        );
        object!(
            l,
            std_list_std_basic_string_char___Counting_std_basic_string_char___,
            |l| {
                temporary!(__tmp_76: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_75: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_77: Value<Counting_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_list_std_basic_string_char___Counting_std_basic_string_char___::constructor_6(
                    l.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_75 = Rc::new(RefCell::new(CxxInitializerList::new(
                            temporary!(
                                __tmp_76 = Rc::new(RefCell::new(Box::<[_]>::from([
                                    {
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    },
                                    {
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    },
                                ])))
                            )
                            .decay(),
                            2
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_77 =
                            Rc::new(RefCell::new(<Counting_std_basic_string_char__>::default()))
                    )),
                )
            }
        );
        {
            temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_79: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_78 = Rc::new(RefCell::new(3)));
                temporary!(__tmp_79 = Rc::new(RefCell::new('c' as i8)));
                std_list_std_basic_string_char___Counting_std_basic_string_char___::emplace_back_46_int_char ( LvalueRef::bind(l .as_pointer() ) , RvalueRef ::bind ( __tmp_78.as_pointer() ) , RvalueRef ::bind ( __tmp_79.as_pointer() ) , )
            }
        };
        {
            std_list_std_basic_string_char___Counting_std_basic_string_char___::pop_front(
                LvalueRef::bind(l.as_pointer()),
            )
        };
        object!(f, std_forward_list_int__Counting_int__, |f| {
            temporary!(__tmp_81: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_80: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<Counting_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_forward_list_int__Counting_int__::constructor_6(
                f.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_80 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_81 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                            .decay(),
                        3
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_82 = Rc::new(RefCell::new(<Counting_int_>::default()))
                )),
            )
        });
        {
            std_forward_list_int__Counting_int__::pop_front(LvalueRef::bind(f.as_pointer()))
        };
        printf!(
            b"%s %d %d %d\n",
            ({
                std_list_std_basic_string_char___Counting_std_basic_string_char___::back_38(
                    LvalueRef::bind(l.as_pointer()),
                )
            })
            .as_pointer()
            .decay(),
            ({ std_forward_list_int__Counting_int__::front_30(LvalueRef::bind(f.as_pointer()),) })
                .as_pointer()
                .read(),
            made_124.with(|rc| *rc.borrow()),
            gone_125.with(|rc| *rc.borrow())
        );
        object!(u, std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___::constructor_1());
        {
            temporary!(__tmp_83: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { temporary!(__tmp_83 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_83.as_pointer() ) , ) }   ).as_pointer() .write( 4 )
        };
        {
            temporary!(__tmp_84: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    temporary!(__tmp_84 = Rc::new(RefCell::new(2)));
                    std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::emplace_49_const_char__ref_arr2arr_int ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"j" ) , RvalueRef ::bind ( __tmp_84.as_pointer() ) , )
                };
            }
        };
        {
            temporary!(__tmp_85: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_85 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"k")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::erase_53 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_85.as_pointer() ) , )
            }
        };
        object!(s,  std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___  , |s| { temporary!(__tmp_87: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_86: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___::constructor_11(s.clone(), ParameterObject::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_87 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"q" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"q" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 3) )))) )  });
        {
            temporary!(__tmp_88: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_89: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!( b"%zu %d %s %d %d\n" ,   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , ) }   ,  (  { temporary!(__tmp_88 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"j" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_88.as_pointer() ) , ) }   ).as_pointer().read()  ,  ( { std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_89 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) }   )))) , ) } ) .decay()  , made_124 .with(|rc| *rc.borrow()) , gone_125 .with(|rc| *rc.borrow()) )
        };
    }
    printf!(
        b"%d\n",
        (made_124.with(|rc| *rc.borrow()) == gone_125.with(|rc| *rc.borrow())) as i32
    );
    object!(
        m,
        std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___::constructor_1()
    );
    {
        temporary!(__tmp_90: Value<Z > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_90 = Rc::new(RefCell::new(Z { z: 0 })));
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::insert_39_struct_Z_0 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_90.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_91: Value<Z > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_91 = Rc::new(RefCell::new(Z { z: 0 })));
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::insert_39_struct_Z_0 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_91.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_92: Value<Z > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_92 = Rc::new(RefCell::new(Z { z: 1 })));
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::insert_39_struct_Z_0 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_92.as_pointer() ) , )
            };
        }
    };
    object!(u, std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___::constructor_1());
    {
        temporary!(__tmp_93: Value<Z > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_93 = Rc::new(RefCell::new(Z { z: 0 })));
                std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::insert_43_struct_Z_0 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_93.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_94: Value<Z > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_94 = Rc::new(RefCell::new(Z { z: 2 })));
                std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::insert_43_struct_Z_0 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_94.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_95: Value<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %d %zu\n",
            {
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            },
            {
                ( { std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(  { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )))) , ) } ) .with(|__s| (*(__s ).0.borrow()) . key )
            },
            {
                std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
            }
        )
    };
    let r: Value<std_reverse_iterator_Proxy_> =
        Rc::new(RefCell::new(<std_reverse_iterator_Proxy_>::default()));
    {
        temporary!(__tmp_96: Value<Proxy_pointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<Proxy_pointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            field!(
                {
                    Proxy_pointer::operator_arrow(LvalueRef::bind(temporary!(
                        __tmp_96 = Rc::new(RefCell::new({
                            std_reverse_iterator_Proxy_::operator_arrow(LvalueRef::bind(
                                r.as_pointer(),
                            ))
                        }))
                    )))
                },
                m
            )
            .read(),
            ((field_ptr!(
                {
                    Proxy_pointer::operator_arrow(LvalueRef::bind(temporary!(
                        __tmp_97 = Rc::new(RefCell::new({
                            std_reverse_iterator_Proxy_::operator_arrow(LvalueRef::bind(
                                r.as_pointer(),
                            ))
                        }))
                    )))
                },
                m
            )) == (field_ptr!(
                ({ std_reverse_iterator_Proxy_::operator_deref(LvalueRef::bind(r.as_pointer()),) })
                    .as_pointer(),
                m
            ))) as i32
        )
    };
    object!(
        n,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        temporary!(__tmp_98: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_98 = Rc::new(RefCell::new(2_i64)));
                temporary!(__tmp_99 = Rc::new(RefCell::new(3)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_9_long_int_0 ( LvalueRef::bind(n .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_98.as_pointer() ) , RvalueRef ::bind ( __tmp_99.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_100: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_100 = Rc::new(RefCell::new('\x02' as i8)));
                temporary!(__tmp_101 = Rc::new(RefCell::new(4)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_9_char_int_0 ( LvalueRef::bind(n .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_100.as_pointer() ) , RvalueRef ::bind ( __tmp_101.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_102: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %d\n" ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , ) }   ,  (  { temporary!(__tmp_102 = Rc::new(RefCell::new(2 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_5 ( LvalueRef::bind(n .as_pointer() ) , RvalueRef ::bind ( __tmp_102.as_pointer() ) , ) }   ).as_pointer().read()  )
    };
    0
}
pub fn allocator_traits_allocate_16(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.as_pointer();
    return {
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_18(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut size: usize,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
    let allocator = allocator.as_pointer();
    return {
        Counting_std___cpp2rust_list_node_std_basic_string_char___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_20(
    allocator: LvalueRef<Counting_std___cpp2rust_forward_node_int__>,
    mut size: usize,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.as_pointer();
    return {
        Counting_std___cpp2rust_forward_node_int__::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_22(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut size: usize,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.as_pointer();
    return {
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_24(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.as_pointer();
    return {
        Counting_std___cpp2rust_tree_node_std_basic_string_char___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_26(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__> {
    let allocator = allocator.as_pointer();
    return {
        Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_28(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut size: usize,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__> {
    let allocator = allocator.as_pointer();
    return {
        Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_17(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_19(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut pointer: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Counting_std___cpp2rust_list_node_std_basic_string_char___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_21(
    allocator: LvalueRef<Counting_std___cpp2rust_forward_node_int__>,
    mut pointer: Ptr<std___cpp2rust_forward_node_int_>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Counting_std___cpp2rust_forward_node_int__::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_23(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut pointer: Ptr<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_25(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Counting_std___cpp2rust_tree_node_std_basic_string_char___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_27(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_pair_const_Key__int__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_29(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut pointer: Ptr<std___cpp2rust_hash_node_std_pair_const_Key__int__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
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
pub struct cpp2rust_library_pair_indexes__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0__1_ {}
pub fn pair_piecewise_131(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple__>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes__,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
            ({ get_6(LvalueRef::bind((first).clone())) })
                .as_pointer()
                .read(),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write(vec![0]);
    };
    return;
}
pub fn pair_piecewise_132(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_const_char__ref_arr5arr_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
            ({ get_6(LvalueRef::bind((first).clone())) })
                .as_pointer()
                .read(),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __bytes = ({ get_7(LvalueRef::bind((second).clone())) }).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    };
    return;
}
pub fn pair_piecewise_133(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_int_refref__char_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
            ({ get_6(LvalueRef::bind((first).clone())) })
                .as_pointer()
                .read(),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __tmp_103 = {
                (({ get_8(LvalueRef::bind((second).clone())) })
                    .as_pointer()
                    .read()) as usize
            };
            vec![
                ({ get_9(LvalueRef::bind((second).clone()),) })
                    .as_pointer()
                    .read();
                (__tmp_103) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
    };
    return;
}
pub fn pair_piecewise_134(
    __return: Ptr<(Value<Vec<i8>>, Value<i32>)>,
    first: LvalueRef<std_tuple_std_basic_string_char__refref_>,
    second: LvalueRef<std_tuple__>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes__,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
            ({ get_10(LvalueRef::bind((first).clone())) })
                .as_pointer()
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write(0_i32);
    };
    return;
}
pub fn pair_construct_126(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref_,
    second: std_tuple__,
) {
    let first: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple__> = Rc::new(RefCell::new(second));
    {
        pair_piecewise_131(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes__>::default(),
        )
    };
    return;
}
pub fn pair_construct_127(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref_,
    second: std_tuple_const_char__ref_arr5arr_,
) {
    let first: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_const_char__ref_arr5arr_> = Rc::new(RefCell::new(second));
    {
        pair_piecewise_132(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes_0_>::default(),
        )
    };
    return;
}
pub fn pair_construct_128(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref_,
    second: std_tuple_int_refref__char_refref_,
) {
    let first: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_int_refref__char_refref_> = Rc::new(RefCell::new(second));
    {
        pair_piecewise_133(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes_0__1_>::default(),
        )
    };
    return;
}
pub fn pair_construct_129(
    __return: Ptr<(Value<Vec<i8>>, Value<i32>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_std_basic_string_char__refref_,
    second: std_tuple__,
) {
    let first: Value<std_tuple_std_basic_string_char__refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple__> = Rc::new(RefCell::new(second));
    {
        pair_piecewise_134(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes__>::default(),
        )
    };
    return;
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Vec<i8>>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Vec<i8>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<i8>>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type IndirectionResult = LvalueRef<(Value<Key>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Key>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    type IndirectionResult = LvalueRef<(Value<Key>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Key>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_basic_string_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_basic_string_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for KeyHash {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_Key_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17Allocator for Counting_std_pair_const_int__std_basic_string_char___ {
    type ValueType = (Value<i32>, Value<Vec<i8>>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<(Value<i32>, Value<Vec<i8>>)>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17Allocator for Own_std_pair_const_Key__int__ {
    type ValueType = (Value<Key>, Value<i32>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<(Value<Key>, Value<i32>)> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<(Value<Key>, Value<i32>)>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17Allocator for Counting_std_basic_string_char__ {
    type ValueType = Vec<i8>;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<Vec<i8>> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<Vec<i8>>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17Allocator for Counting_std_pair_const_std_basic_string_char___int__ {
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<(Value<Vec<i8>>, Value<i32>)>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Counting_std_pair_const_int__std_basic_string_char___
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Own_std_pair_const_Key__int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counting_std_basic_string_char__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Counting_std_pair_const_std_basic_string_char___int__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counting_std_pair_const_int__std_basic_string_char___ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Own_std_pair_const_Key__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counting_std_basic_string_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counting_std_pair_const_std_basic_string_char___int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_forward_list_int__Counting_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__Counting_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_int__Counting_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__Counting_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___Counting_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___Counting_std_basic_string_char___::move_assign is never defined"
        )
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
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char__refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_basic_string_char__refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char__refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_basic_string_char__refref_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = piecewise_construct_0.with(|_| ());
    let _ = made_124.with(|_| ());
    let _ = gone_125.with(|_| ());
    let _ = point_130.with(|_| ());
}
