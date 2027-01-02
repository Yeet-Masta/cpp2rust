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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *mut (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<(i32, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *const (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_tree_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *mut (Key, i32);
    type Reference = LvalueRef<(Key, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Key__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *const (Key, i32);
    type Reference = LvalueRef<Const<(Key, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_Proxy_ {
    base_: Proxy,
}
impl std_reverse_iterator_Proxy_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = this.as_ptr() as *const std_reverse_iterator_Proxy_;
        let mut position: Proxy = (*this).base_;
        Proxy::operator_dec(LvalueRef::bind(&raw mut position));
        return LvalueRef::bind(
            &mut (*((Proxy::operator_deref(LvalueRef::bind(&raw const position))).as_ptr()
                as *mut Point)),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> Proxy_pointer {
        let this = this.as_ptr() as *const std_reverse_iterator_Proxy_;
        let mut position: Proxy = (*this).base_;
        Proxy::operator_dec(LvalueRef::bind(&raw mut position));
        {
            return Proxy::operator_arrow(LvalueRef::bind(&raw const position));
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
        unsafe {
            std_reverse_iterator_Proxy_ {
                base_: <Proxy>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: EmptyObject,
}
pub static mut piecewise_construct_0: std::cell::LazyCell<std_piecewise_construct_t> =
    std::cell::LazyCell::new(|| unsafe { <std_piecewise_construct_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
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
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 5],
    ) {
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *const [libc::c_char; 5],
}
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_ {}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_;
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut libc::c_char;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *mut libc::c_char,
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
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
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Vec<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut Vec<libc::c_char>;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *mut Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_>,
) -> *const [libc::c_char; 5] {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_;
    return (*elements).element;
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
) -> LvalueRef<i32> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
) -> LvalueRef<libc::c_char> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_;
    return LvalueRef::bind((*elements).element);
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
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = values.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_2_1(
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
pub struct std_tuple_int_refref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_int_refref_;
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_const_char__ref_arr5arr_ {
    pub unsafe fn constructor_2_1(this: *mut Self, values: *const [libc::c_char; 5]) {
        std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            values,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_const_char__ref_arr5arr__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple_const_char__ref_arr5arr_ {
    pub __elements: std___cpp2rust_tuple_elements_0__const_char__ref_arr5arr_,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<libc::c_char>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int_refref__char_refref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref__char_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_int_refref__char_refref_;
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_std_basic_string_char__refref_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<Vec<libc::c_char>>) {
        let values = values.as_ptr() as *mut Vec<libc::c_char>;
        std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_::constructor_2_1(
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
pub struct std_tuple_std_basic_string_char__refref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_basic_string_char__refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_,
}
impl std_tuple_std_basic_string_char__refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_basic_string_char__refref_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_std_basic_string_char__refref_;
        std___cpp2rust_tuple_elements_0__std_basic_string_char__refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_7(t: LvalueRef<std_tuple_const_char__ref_arr5arr_>) -> *const [libc::c_char; 5] {
    let t = t.as_ptr() as *mut std_tuple_const_char__ref_arr5arr_;
    return __cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements));
}
pub unsafe fn get_8(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_refref__char_refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_9(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<libc::c_char> {
    let t = t.as_ptr() as *mut std_tuple_int_refref__char_refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut libc::c_char,
    );
}
pub unsafe fn get_10(
    t: LvalueRef<std_tuple_std_basic_string_char__refref_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = t.as_ptr() as *mut std_tuple_std_basic_string_char__refref_;
    return LvalueRef::bind(
        (__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut Vec<libc::c_char>,
    );
}
pub unsafe fn forward_as_tuple_11(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = values.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub unsafe fn forward_as_tuple_12() -> std_tuple__ {
    return <std_tuple__>::default();
}
pub unsafe fn forward_as_tuple_13(
    values: *const [libc::c_char; 5],
) -> std_tuple_const_char__ref_arr5arr_ {
    return {
        let mut __v: std_tuple_const_char__ref_arr5arr_ = ZeroInitialization::zero_init();
        std_tuple_const_char__ref_arr5arr_::constructor_2_1(&raw mut __v, values);
        __v
    };
}
pub unsafe fn forward_as_tuple_14(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<libc::c_char>,
) -> std_tuple_int_refref__char_refref_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut libc::c_char;
    return {
        let mut __v: std_tuple_int_refref__char_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref__char_refref_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn forward_as_tuple_15(
    values: RvalueRef<Vec<libc::c_char>>,
) -> std_tuple_std_basic_string_char__refref_ {
    let values = values.as_ptr() as *mut Vec<libc::c_char>;
    return {
        let mut __v: std_tuple_std_basic_string_char__refref_ = ZeroInitialization::zero_init();
        std_tuple_std_basic_string_char__refref_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____
{
    pub allocator: Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    pub object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___ >>, ) { let other =  other.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___  ; Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_16 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____  ; let mut released : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____  ; if ! ( ( ( * this ) . object ).is_null() ) {   { let _allocator: *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = ( * this ) . object ; allocator_traits_deallocate_17 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___
{
    pub allocator: Counting_std___cpp2rust_list_node_std_basic_string_char___,
    pub object: *mut std___cpp2rust_list_node_std_basic_string_char__,
}
impl std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Counting_std_basic_string_char__ >>, ) { let other =  other.as_ptr() as *const Counting_std_basic_string_char__  ; Counting_std___cpp2rust_list_node_std_basic_string_char___::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_18 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___  ; let mut released : *mut std___cpp2rust_list_node_std_basic_string_char__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___  ; if ! ( ( ( * this ) . object ).is_null() ) {   { let _allocator: *mut Counting_std___cpp2rust_list_node_std_basic_string_char___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_list_node_std_basic_string_char__  = ( * this ) . object ; allocator_traits_deallocate_19 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__ {
    pub allocator: Counting_std___cpp2rust_forward_node_int__,
    pub object: *mut std___cpp2rust_forward_node_int_,
}
impl std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__ {
    pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Counting_int_>>) {
        let other = other.as_ptr() as *const Counting_int_;
        Counting_std___cpp2rust_forward_node_int__::constructor_2_1(
            &raw mut (*this).allocator,
            LvalueRef::bind(other),
        );
        (&raw mut (*this).object).write(allocator_traits_allocate_20(
            LvalueRef::bind(&mut (*this).allocator),
            1_usize,
        ));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_forward_node_int_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__;
        let mut released: *mut std___cpp2rust_forward_node_int_ = (*this).object;
        (*this).object = std::ptr::null_mut();
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__;
        if !(((*this).object).is_null()) {
            {
                let _allocator: *mut Counting_std___cpp2rust_forward_node_int__ =
                    &mut (*this).allocator;
                let _pointer: *mut std___cpp2rust_forward_node_int_ = (*this).object;
                allocator_traits_deallocate_21(LvalueRef::bind(_allocator), _pointer, 1_usize)
            };
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___
{
    pub allocator: Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    pub object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
}
impl std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__ >>, ) { let other =  other.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__  ; Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_22 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___  ; let mut released : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___  ; if ! ( ( ( * this ) . object ).is_null() ) {   { let _allocator: *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . object ; allocator_traits_deallocate_23 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___
{
    pub allocator: Counting_std___cpp2rust_tree_node_std_basic_string_char___,
    pub object: *mut std___cpp2rust_tree_node_std_basic_string_char__,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Counting_std_basic_string_char__ >>, ) { let other =  other.as_ptr() as *const Counting_std_basic_string_char__  ; Counting_std___cpp2rust_tree_node_std_basic_string_char___::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_24 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___  ; let mut released : *mut std___cpp2rust_tree_node_std_basic_string_char__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___  ; if ! ( ( ( * this ) . object ).is_null() ) {   { let _allocator: *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_basic_string_char__  = ( * this ) . object ; allocator_traits_deallocate_25 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___
{
    pub allocator: Own_std___cpp2rust_tree_node_std_pair_const_Key__int___,
    pub object: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Own_std_pair_const_Key__int__ >>, ) { let other =  other.as_ptr() as *const Own_std_pair_const_Key__int__  ; Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_26 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___  ; let mut released : *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___  ; if ! ( ( ( * this ) . object ).is_null() ) {   { let _allocator: *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__  = ( * this ) . object ; allocator_traits_deallocate_27 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___
{
    pub allocator: Own_std___cpp2rust_hash_node_std_pair_const_Key__int___,
    pub object: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
}
impl std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<Own_std_pair_const_Key__int__ >>, ) { let other =  other.as_ptr() as *const Own_std_pair_const_Key__int__  ; Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::constructor_2_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_28 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___  ; let mut released : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___  ; if ! ( ( ( * this ) . object ).is_null() ) {   { let _allocator: *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__  = ( * this ) . object ; allocator_traits_deallocate_29 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_ { pub unsafe fn start ( mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) { ;
;
{ let __p: *mut std___cpp2rust_tree_link  = (  (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) as *mut ::libc::c_void   ).cast(); (__p).write(<std___cpp2rust_tree_link >::default() ) ;
__p } ;
} pub unsafe fn get ( mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> *mut (i32, Vec<libc::c_char>) { return  & mut ( * node ) . value   ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_ {
    pub unsafe fn start(mut node: *mut std___cpp2rust_list_node_std_basic_string_char__) {
        {
            let __p: *mut std___cpp2rust_list_link =
                ((base_ptr!(node, __base) as *mut std___cpp2rust_list_link) as *mut ::libc::c_void)
                    .cast();
            (__p).write(<std___cpp2rust_list_link>::default());
            __p
        };
    }
    pub unsafe fn get(
        mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    ) -> *mut Vec<libc::c_char> {
        return &mut (*node).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_ {
    pub unsafe fn start(mut node: *mut std___cpp2rust_forward_node_int_) {
        {
            let __p: *mut std___cpp2rust_forward_link = ((base_ptr!(node, __base)
                as *mut std___cpp2rust_forward_link)
                as *mut ::libc::c_void)
                .cast();
            (__p).write(<std___cpp2rust_forward_link>::default());
            __p
        };
    }
    pub unsafe fn get(mut node: *mut std___cpp2rust_forward_node_int_) -> *mut i32 {
        return &mut (*node).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_ { pub unsafe fn start ( mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , ) { ;
;
{ let __p: *mut std___cpp2rust_hash_link  = (  (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) as *mut ::libc::c_void   ).cast(); (__p).write(<std___cpp2rust_hash_link >::default() ) ;
__p } ;
} pub unsafe fn get ( mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , ) -> *mut (Vec<libc::c_char>, i32) { return  & mut ( * node ) . value   ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_ {
    pub unsafe fn start(mut node: *mut std___cpp2rust_tree_node_std_basic_string_char__) {
        {
            let __p: *mut std___cpp2rust_tree_link =
                ((base_ptr!(node, __base) as *mut std___cpp2rust_tree_link) as *mut ::libc::c_void)
                    .cast();
            (__p).write(<std___cpp2rust_tree_link>::default());
            __p
        };
    }
    pub unsafe fn get(
        mut node: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    ) -> *mut Vec<libc::c_char> {
        return &mut (*node).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_ {
    pub unsafe fn start(mut node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__) {
        {
            let __p: *mut std___cpp2rust_tree_link =
                ((base_ptr!(node, __base) as *mut std___cpp2rust_tree_link) as *mut ::libc::c_void)
                    .cast();
            (__p).write(<std___cpp2rust_tree_link>::default());
            __p
        };
    }
    pub unsafe fn get(
        mut node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
    ) -> *mut (Key, i32) {
        return &mut (*node).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_ {
    pub unsafe fn start(mut node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__) {
        {
            let __p: *mut std___cpp2rust_hash_link =
                ((base_ptr!(node, __base) as *mut std___cpp2rust_hash_link) as *mut ::libc::c_void)
                    .cast();
            (__p).write(<std___cpp2rust_hash_link>::default());
            __p
        };
    }
    pub unsafe fn get(
        mut node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
    ) -> *mut (Key, i32) {
        return &mut (*node).value;
    }
}
pub unsafe fn __cpp2rust_construct_node_30(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    args: RvalueRef<(i32, Vec<libc::c_char>)>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( node , ) ;
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( node , ) , RvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_31(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::start(
            node,
        );
        Counting_std___cpp2rust_list_node_std_basic_string_char___::construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::get ( node , ) , LvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_32(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<libc::c_char>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut libc::c_char;
    {
        std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::start(
            node,
        );
        Counting_std___cpp2rust_list_node_std_basic_string_char___::construct_5_class_std_basic_string_char__int_char ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::get ( node , ) , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_33(
    allocator: LvalueRef<Counting_std___cpp2rust_forward_node_int__>,
    mut node: *mut std___cpp2rust_forward_node_int_,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
    let args = args.as_ptr() as *const i32;
    {
        std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_::start(node);
        Counting_std___cpp2rust_forward_node_int__::construct_5_int_const_int_ref(
            LvalueRef::bind(&raw mut (*allocator)),
            std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_::get(node),
            LvalueRef::bind(args),
        );
    }
}
pub unsafe fn __cpp2rust_construct_node_34(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    args_2: *const [libc::c_char; 2],
    args_3: RvalueRef<i32>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( node , ) ;
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_char__ref_arr2arr_int ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( node , ) , args_2 , RvalueRef ::bind ( args_3 ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_35(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut node: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::start(
            node,
        );
        Counting_std___cpp2rust_tree_node_std_basic_string_char___::construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::get ( node , ) , LvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_36(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
    args: RvalueRef<Z>,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
    let args = args.as_ptr() as *mut Z;
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_::start ( node , ) ;
        Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::construct_5_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_Key__int____void_::get ( node , ) , LvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_37(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
    args: RvalueRef<Z>,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
    let args = args.as_ptr() as *mut Z;
    {
        std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_::start ( node , ) ;
        Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::construct_5_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_Key__int____void_::get ( node , ) , LvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_38(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( node , ) ;
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( node , ) , LvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_39(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
    args: LvalueRef<Const<(Key, i32)>>,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
    let args = args.as_ptr() as *const (Key, i32);
    {
        {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ =
                (node as *mut ::libc::c_void).cast();
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_40(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
    args: RvalueRef<(Key, i32)>,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
    let args = args.as_ptr() as *mut (Key, i32);
    {
        {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ =
                (node as *mut ::libc::c_void).cast();
            std___cpp2rust_tree_node_std_pair_const_Key__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_41(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut node: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::start(
            node,
        );
        Counting_std___cpp2rust_tree_node_std_basic_string_char___::construct_5_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::get ( node , ) , RvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_42(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    args: LvalueRef<(Vec<libc::c_char>, i32)>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( node , ) ;
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( node , ) , LvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_43(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( node , ) ;
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( node , ) , RvalueRef ::bind ( args ) , ) ;
    }
}
pub unsafe fn __cpp2rust_construct_node_44(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
    args: LvalueRef<(Key, i32)>,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
    let args = args.as_ptr() as *mut (Key, i32);
    {
        {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ =
                (node as *mut ::libc::c_void).cast();
            std___cpp2rust_hash_node_std_pair_const_Key__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_45(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
    args: RvalueRef<(Key, i32)>,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
    let args = args.as_ptr() as *mut (Key, i32);
    {
        {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ =
                (node as *mut ::libc::c_void).cast();
            std___cpp2rust_hash_node_std_pair_const_Key__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_46(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<i32>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    let key = key.as_ptr() as *mut i32;
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( node , ) ;
        {
            temporary!(__tmp_0: std_tuple_int_refref_ = ZeroInitialization::zero_init());
            temporary!(__tmp_1: std_tuple__ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*allocator);
                let _p: *mut (i32, Vec<libc::c_char>)  = std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( node , ) ;
                temporary!(__tmp_0 = forward_as_tuple_11(RvalueRef::bind(key),));
                temporary!(__tmp_1 = forward_as_tuple_12());
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple__ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut piecewise_construct_0)) ) , RvalueRef ::bind ( & mut __tmp_0 ) , RvalueRef ::bind ( & mut __tmp_1 ) , )
            }
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_47(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<i32>,
    args: *const [libc::c_char; 5],
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    let key = key.as_ptr() as *mut i32;
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( node , ) ;
        {
            temporary!(__tmp_2: std_tuple_int_refref_ = ZeroInitialization::zero_init());
            temporary!(__tmp_3: std_tuple_const_char__ref_arr5arr_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*allocator);
                let _p: *mut (i32, Vec<libc::c_char>)  = std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( node , ) ;
                temporary!(__tmp_2 = forward_as_tuple_11(RvalueRef::bind(key),));
                temporary!(__tmp_3 = forward_as_tuple_13(args,));
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_const_char__ref_arr5arr_ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut piecewise_construct_0)) ) , RvalueRef ::bind ( & mut __tmp_2 ) , RvalueRef ::bind ( & mut __tmp_3 ) , )
            }
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_48(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<i32>,
    args_4: RvalueRef<i32>,
    args_5: RvalueRef<libc::c_char>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    let key = key.as_ptr() as *mut i32;
    let args_4 = args_4.as_ptr() as *mut i32;
    let args_5 = args_5.as_ptr() as *mut libc::c_char;
    {
        std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::start ( node , ) ;
        {
            temporary!(__tmp_4: std_tuple_int_refref_ = ZeroInitialization::zero_init());
            temporary!(__tmp_5: std_tuple_int_refref__char_refref_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*allocator);
                let _p: *mut (i32, Vec<libc::c_char>)  = std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( node , ) ;
                temporary!(__tmp_4 = forward_as_tuple_11(RvalueRef::bind(key),));
                temporary!(
                    __tmp_5 =
                        forward_as_tuple_14(RvalueRef::bind(args_4), RvalueRef::bind(args_5),)
                );
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut piecewise_construct_0)) ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( & mut __tmp_5 ) , )
            }
        };
    }
}
pub unsafe fn __cpp2rust_construct_node_49(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    mut _a2: std___cpp2rust_mapped,
    key: RvalueRef<Vec<libc::c_char>>,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
    let key = key.as_ptr() as *mut Vec<libc::c_char>;
    {
        std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::start ( node , ) ;
        {
            temporary!(__tmp_6: std_tuple_std_basic_string_char__refref_ = ZeroInitialization::zero_init());
            temporary!(__tmp_7: std_tuple__ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*allocator);
                let _p: *mut (Vec<libc::c_char>, i32)  = std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( node , ) ;
                temporary!(__tmp_6 = forward_as_tuple_15(RvalueRef::bind(key),));
                temporary!(__tmp_7 = forward_as_tuple_12());
                Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_class_std_basic_string_char__refref__class_std_tuple__ ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut piecewise_construct_0)) ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( & mut __tmp_7 ) , )
            }
        };
    }
}
pub unsafe fn __cpp2rust_new_node_50(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = allocation . object ;
                __cpp2rust_construct_node_46(
                    LvalueRef::bind(_allocator),
                    _node,
                    *args_1,
                    RvalueRef::bind(args_2),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_51(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: *const [libc::c_char; 5],
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = allocation . object ;
                __cpp2rust_construct_node_47(
                    LvalueRef::bind(_allocator),
                    _node,
                    *args_1,
                    RvalueRef::bind(args_2),
                    args_3,
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_52(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args: RvalueRef<(i32, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = allocation . object ;
                __cpp2rust_construct_node_30(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_53(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<libc::c_char>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    let args_4 = args_4.as_ptr() as *mut libc::c_char;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = allocation . object ;
                let _key: *mut i32 = args_2;
                let _args_4: *mut i32 = args_3;
                __cpp2rust_construct_node_48(
                    LvalueRef::bind(_allocator),
                    _node,
                    *args_1,
                    RvalueRef::bind(_key),
                    RvalueRef::bind(_args_4),
                    RvalueRef::bind(args_4),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_54(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_list_node_std_basic_string_char___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_list_node_std_basic_string_char__ =
                    allocation.object;
                __cpp2rust_construct_node_31(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_55(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<libc::c_char>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut libc::c_char;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_list_node_std_basic_string_char___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_list_node_std_basic_string_char__ =
                    allocation.object;
                __cpp2rust_construct_node_32(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_56(
    allocator: LvalueRef<Const<Counting_int_>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = allocator.as_ptr() as *const Counting_int_;
    let args = args.as_ptr() as *const i32;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_forward_node_int__ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_forward_node_int_ = allocation.object;
                __cpp2rust_construct_node_33(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_forward_node_int___Counting_int__::release(
            LvalueRef::bind(&raw mut allocation),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_57(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = allocation . object ;
                __cpp2rust_construct_node_49(
                    LvalueRef::bind(_allocator),
                    _node,
                    *args_1,
                    RvalueRef::bind(args_2),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_58(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args_1: *const [libc::c_char; 2],
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = allocation . object ;
                __cpp2rust_construct_node_34(
                    LvalueRef::bind(_allocator),
                    _node,
                    args_1,
                    RvalueRef::bind(args_2),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_59(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__ =
                    allocation.object;
                __cpp2rust_construct_node_35(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_60(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<Z>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    let args = args.as_ptr() as *mut Z;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ =
                    allocation.object;
                __cpp2rust_construct_node_36(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_61(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<Z>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    let args = args.as_ptr() as *mut Z;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ =
                    allocation.object;
                __cpp2rust_construct_node_37(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_62(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_63(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_64(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = allocation . object ;
                __cpp2rust_construct_node_38(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____Counting_std_pair_const_int__std_basic_string_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_65(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: LvalueRef<Const<(Key, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    let args = args.as_ptr() as *const (Key, i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ =
                    allocation.object;
                __cpp2rust_construct_node_39(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_66(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<(Key, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    let args = args.as_ptr() as *mut (Key, i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ =
                    allocation.object;
                __cpp2rust_construct_node_40(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_67(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_68(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_69(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__ =
                    allocation.object;
                __cpp2rust_construct_node_41(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_basic_string_char____Counting_std_basic_string_char___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_70(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args: LvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = allocation . object ;
                __cpp2rust_construct_node_42(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_71(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___  = & mut allocation . allocator ;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = allocation . object ;
                __cpp2rust_construct_node_43(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____Counting_std_pair_const_std_basic_string_char___int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_72(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: LvalueRef<(Key, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    let args = args.as_ptr() as *mut (Key, i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ =
                    allocation.object;
                __cpp2rust_construct_node_44(
                    LvalueRef::bind(_allocator),
                    _node,
                    LvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_73(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    args: RvalueRef<(Key, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    let args = args.as_ptr() as *mut (Key, i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let _allocator: *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ =
                    &mut allocation.allocator;
                let _node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ =
                    allocation.object;
                __cpp2rust_construct_node_45(
                    LvalueRef::bind(_allocator),
                    _node,
                    RvalueRef::bind(args),
                )
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_Key__int____Own_std_pair_const_Key__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_74(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
) {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    {
        if !((object).is_null()) {
            object!(rebound, Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::constructor_2_1(LvalueRef::bind(allocator )));
            {
                Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::destroy_6_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(&raw mut rebound ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____void_::get ( object , ) , ) ;
            }
            allocator_traits_deallocate_17(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_75(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    mut object: *mut std___cpp2rust_list_node_std_basic_string_char__,
) {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Counting_std___cpp2rust_list_node_std_basic_string_char___::constructor_2_1(
                    LvalueRef::bind(allocator)
                )
            );
            {
                Counting_std___cpp2rust_list_node_std_basic_string_char___::destroy_6_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut rebound ) , std___cpp2rust_node_element_std___cpp2rust_list_node_std_basic_string_char____void_::get ( object , ) , ) ;
            }
            allocator_traits_deallocate_19(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_76(
    allocator: LvalueRef<Const<Counting_int_>>,
    mut object: *mut std___cpp2rust_forward_node_int_,
) {
    let allocator = allocator.as_ptr() as *const Counting_int_;
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Counting_std___cpp2rust_forward_node_int__::constructor_2_1(LvalueRef::bind(
                    allocator
                ))
            );
            {
                Counting_std___cpp2rust_forward_node_int__::destroy_6_int(
                    LvalueRef::bind(&raw mut rebound),
                    std___cpp2rust_node_element_std___cpp2rust_forward_node_int___void_::get(
                        object,
                    ),
                );
            }
            allocator_traits_deallocate_21(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_77(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
) {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    {
        if !((object).is_null()) {
            object!(rebound, Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::constructor_2_1(LvalueRef::bind(allocator )));
            {
                Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::destroy_6_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(&raw mut rebound ) , std___cpp2rust_node_element_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____void_::get ( object , ) , ) ;
            }
            allocator_traits_deallocate_23(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_78(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    mut object: *mut std___cpp2rust_tree_node_std_basic_string_char__,
) {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Counting_std___cpp2rust_tree_node_std_basic_string_char___::constructor_2_1(
                    LvalueRef::bind(allocator)
                )
            );
            {
                Counting_std___cpp2rust_tree_node_std_basic_string_char___::destroy_6_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut rebound ) , std___cpp2rust_node_element_std___cpp2rust_tree_node_std_basic_string_char____void_::get ( object , ) , ) ;
            }
            allocator_traits_deallocate_25(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_79(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
) {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::constructor_2_1(
                    LvalueRef::bind(allocator)
                )
            );
            {}
            allocator_traits_deallocate_27(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_80(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
) {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    {
        if !((object).is_null()) {
            object!(
                rebound,
                Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::constructor_2_1(
                    LvalueRef::bind(allocator)
                )
            );
            {}
            allocator_traits_deallocate_29(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_81(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_82(
    allocator: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) -> Counting_std_pair_const_int__std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    {
        return {
            let mut __v: Counting_std_pair_const_int__std_basic_string_char___ =
                ZeroInitialization::zero_init();
            <Counting_std_pair_const_int__std_basic_string_char___  as AllocatorTraits>::select_on_container_copy_construction( &raw mut __v , (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_83(
    allocator: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) -> Own_std_pair_const_Key__int__ {
    let allocator = allocator.as_ptr() as *const Own_std_pair_const_Key__int__;
    {
        return {
            let mut __v: Own_std_pair_const_Key__int__ = ZeroInitialization::zero_init();
            <Own_std_pair_const_Key__int__  as AllocatorTraits>::select_on_container_copy_construction( &raw mut __v , (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_84(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_85(
    allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
) -> Counting_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
    {
        return {
            let mut __v: Counting_std_basic_string_char__ = ZeroInitialization::zero_init();
            <Counting_std_basic_string_char__  as AllocatorTraits>::select_on_container_copy_construction( &raw mut __v , (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_86(
    allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) -> Counting_std_pair_const_std_basic_string_char___int__ {
    let allocator =
        allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    {
        return {
            let mut __v: Counting_std_pair_const_std_basic_string_char___int__ =
                ZeroInitialization::zero_init();
            <Counting_std_pair_const_std_basic_string_char___int__  as AllocatorTraits>::select_on_container_copy_construction( &raw mut __v , (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_87(
    a: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    b: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) -> bool {
    let a = a.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let b = b.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_88(
    a: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    b: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) -> bool {
    let a = a.as_ptr() as *const Own_std_pair_const_Key__int__;
    let b = b.as_ptr() as *const Own_std_pair_const_Key__int__;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_89(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_90(
    a: LvalueRef<Const<Counting_std_basic_string_char__>>,
    b: LvalueRef<Const<Counting_std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const Counting_std_basic_string_char__;
    let b = b.as_ptr() as *const Counting_std_basic_string_char__;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_91(
    a: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    b: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) -> bool {
    let a = a.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    let b = b.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_92(
    a: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    b: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) -> bool {
    let a = a.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    let b = b.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    {
        return __cpp2rust_same_allocator_87(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_93(
    a: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    b: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) -> bool {
    let a = a.as_ptr() as *const Own_std_pair_const_Key__int__;
    let b = b.as_ptr() as *const Own_std_pair_const_Key__int__;
    {
        return __cpp2rust_same_allocator_88(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_94(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_95(
    a: LvalueRef<Const<Counting_std_basic_string_char__>>,
    b: LvalueRef<Const<Counting_std_basic_string_char__>>,
) -> bool {
    let a = a.as_ptr() as *const Counting_std_basic_string_char__;
    let b = b.as_ptr() as *const Counting_std_basic_string_char__;
    {
        return __cpp2rust_same_allocator_90(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_96(
    a: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    b: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) -> bool {
    let a = a.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    let b = b.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    {
        return __cpp2rust_same_allocator_91(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_97(
    allocator: LvalueRef<Counting_std_pair_const_int__std_basic_string_char___>,
    other: LvalueRef<Counting_std_pair_const_int__std_basic_string_char___>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std_pair_const_int__std_basic_string_char___;
    let other = other.as_ptr() as *mut Counting_std_pair_const_int__std_basic_string_char___;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_98(
    allocator: LvalueRef<Own_std_pair_const_Key__int__>,
    other: LvalueRef<Own_std_pair_const_Key__int__>,
) {
    let allocator = allocator.as_ptr() as *mut Own_std_pair_const_Key__int__;
    let other = other.as_ptr() as *mut Own_std_pair_const_Key__int__;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_99(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_100(
    allocator: LvalueRef<Counting_std_basic_string_char__>,
    other: LvalueRef<Counting_std_basic_string_char__>,
) {
    let allocator = allocator.as_ptr() as *mut Counting_std_basic_string_char__;
    let other = other.as_ptr() as *mut Counting_std_basic_string_char__;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_101(
    allocator: LvalueRef<Counting_std_pair_const_std_basic_string_char___int__>,
    other: LvalueRef<Counting_std_pair_const_std_basic_string_char___int__>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std_pair_const_std_basic_string_char___int__;
    let other = other.as_ptr() as *mut Counting_std_pair_const_std_basic_string_char___int__;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_102(
    allocator: LvalueRef<Counting_std_pair_const_int__std_basic_string_char___>,
    other: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std_pair_const_int__std_basic_string_char___;
    let other = other.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_103(
    allocator: LvalueRef<Own_std_pair_const_Key__int__>,
    other: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
) {
    let allocator = allocator.as_ptr() as *mut Own_std_pair_const_Key__int__;
    let other = other.as_ptr() as *const Own_std_pair_const_Key__int__;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_104(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_105(
    allocator: LvalueRef<Counting_std_basic_string_char__>,
    other: LvalueRef<Const<Counting_std_basic_string_char__>>,
) {
    let allocator = allocator.as_ptr() as *mut Counting_std_basic_string_char__;
    let other = other.as_ptr() as *const Counting_std_basic_string_char__;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_106(
    allocator: LvalueRef<Counting_std_pair_const_std_basic_string_char___int__>,
    other: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std_pair_const_std_basic_string_char___int__;
    let other = other.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_equal_to_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (&(*a)) == (&(*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_Key_ {
    __empty: EmptyObject,
}
impl std_equal_to_Key_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Key>>,
        b: LvalueRef<Const<Key>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_Key_;
        let a = a.as_ptr() as *const Key;
        let b = b.as_ptr() as *const Key;
        return Key::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_Key_ {
    __empty: EmptyObject,
}
impl std_less_Key_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Key>>,
        b: LvalueRef<Const<Key>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_Key_;
        let a = a.as_ptr() as *const Key;
        let b = b.as_ptr() as *const Key;
        return Key::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, Vec<libc::c_char>);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_Key__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_Key__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(Key, i32)>>) -> LvalueRef<Const<Key>> {
        let value = value.as_ptr() as *const (Key, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    pub __allocator_: *mut Counting_std_pair_const_int__std_basic_string_char___,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut Counting_std_pair_const_int__std_basic_string_char___ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const Counting_std_pair_const_int__std_basic_string_char___  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_74 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut Counting_std_pair_const_std_basic_string_char___int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut Counting_std_pair_const_std_basic_string_char___int__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const Counting_std_pair_const_std_basic_string_char___int__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_77 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    pub __allocator_: *mut Counting_std_basic_string_char__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___  ; let mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut Counting_std_basic_string_char__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const Counting_std_basic_string_char__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_basic_string_char__  = ( * this ) . __node_ ; __cpp2rust_delete_78 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
    pub __allocator_: *mut Own_std_pair_const_Key__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut Own_std_pair_const_Key__int__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const Own_std_pair_const_Key__int__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__  = ( * this ) . __node_ ; __cpp2rust_delete_79 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
    pub __allocator_: *mut Own_std_pair_const_Key__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut Own_std_pair_const_Key__int__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const Own_std_pair_const_Key__int__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__  = ( * this ) . __node_ ; __cpp2rust_delete_80 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_81 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____Counting_std_pair_const_int__std_basic_string_char____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___Counting_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___Counting_std_basic_string_char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_Key__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_Key__int____std_pair_const_Key__int___Own_std_pair_const_Key__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_link {
    pub next: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_forward_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_node_int_ {
    pub __base: std___cpp2rust_forward_link,
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_forward_node_int_, __base)
                as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_;
        let mut old: std___cpp2rust_forward_iterator_int__false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_forward_list_int__Counting_int__ {
    head_: *mut std___cpp2rust_forward_link,
    allocator_: Counting_int_,
}
impl std_forward_list_int__Counting_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<Counting_int_>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const Counting_int_;
        (&raw mut (*this).head_).write(Box::leak(Box::<std___cpp2rust_forward_link>::new(
            <std___cpp2rust_forward_link>::default(),
        )) as *mut std___cpp2rust_forward_link);
        (&raw mut (*this).allocator_).write(*allocator);
        {
            temporary!(__tmp_8: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_8 = std_forward_list_int__Counting_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_forward_list_int__Counting_int__::insert_after_40_const_int_ptr_0(
                    LvalueRef::bind(__object),
                    _position,
                    _first,
                    _last,
                )
            }
        };
    }
    pub unsafe fn before_begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, (*this).head_);
            __v
        };
    }
    pub unsafe fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn front_30(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).head_).next,
                std___cpp2rust_forward_node_int_,
                __base
            ) as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_forward_node_int_ =
                std_forward_list_int__Counting_int__::__unlink_after((*this).head_);
            std_forward_list_int__Counting_int__::__delete(LvalueRef::bind(__object), _node)
        };
    }
    pub unsafe fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        'loop_: while ((*first.__link_).next) != (last.__link_) {
            std_forward_list_int__Counting_int__::__delete(
                LvalueRef::bind(this),
                std_forward_list_int__Counting_int__::__unlink_after(first.__link_),
            );
        }
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        {
            temporary!(__tmp_9: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_10: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _first: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_9 = std_forward_list_int__Counting_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_10 = std_forward_list_int__Counting_int__::end_25(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_int__Counting_int__::erase_after_43(
                    LvalueRef::bind(__object),
                    _first,
                    _last,
                )
            }
        };
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_forward_node_int_) {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        __cpp2rust_delete_76(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __link(
        mut before: *mut std___cpp2rust_forward_link,
        mut link: *mut std___cpp2rust_forward_link,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        (*link).next = (*before).next;
        (*before).next = link;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink_after(
        mut before: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let mut link: *mut std___cpp2rust_forward_link = (*before).next;
        (*before).next = (*link).next;
        return derived_ptr!(link, std___cpp2rust_forward_node_int_, __base)
            as *mut std___cpp2rust_forward_node_int_;
    }
    pub unsafe fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2(position.__link_)
        );
        'loop_: while (first) != (last) {
            MoveAssignable::move_assign(
                (&mut inserted).bind_lvalue(),
                (&mut (std_forward_list_int__Counting_int__::__link(
                    inserted.__link_,
                    base_ptr!(
                        std_forward_list_int__Counting_int__::__new_65_const_int_ref(
                            LvalueRef::bind(this),
                            LvalueRef::bind(&(*first)),
                        ),
                        __base
                    ) as *mut std___cpp2rust_forward_link,
                )))
                    .bind_rvalue(),
            )
            .as_ptr();
            first.prefix_inc();
        }
        return inserted;
    }
    unsafe fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_56(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_forward_list_int__Counting_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_forward_list_int__Counting_int__;
        std_forward_list_int__Counting_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).head_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: Counting_std_basic_string_char__,
}
impl std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
        allocator: LvalueRef<Const<Counting_std_basic_string_char__>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>;
        let allocator = allocator.as_ptr() as *const Counting_std_basic_string_char__;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(*allocator);
        std_list_std_basic_string_char___Counting_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
        {
            temporary!(__tmp_11: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_11 = std_list_std_basic_string_char___Counting_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                let _first: *const Vec<libc::c_char> = (*values).begin();
                let _last: *const Vec<libc::c_char> = (*values).end();
                std_list_std_basic_string_char___Counting_std_basic_string_char___::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn back_38(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_list_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_std_basic_string_char__ = {
                let _link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
                std_list_std_basic_string_char___Counting_std_basic_string_char___::__unlink(
                    LvalueRef::bind(this),
                    _link,
                )
            };
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__delete(
                LvalueRef::bind(__object),
                _node,
            )
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                derived_ptr!(
                    link,
                    std___cpp2rust_list_node_std_basic_string_char__,
                    __base
                ) as *mut std___cpp2rust_list_node_std_basic_string_char__,
            );
            link = next;
        }
        std_list_std_basic_string_char___Counting_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
    }
    unsafe fn __delete(
        this: LvalueRef<Self>,
        mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        __cpp2rust_delete_75(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                link,
            );
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(
            link,
            std___cpp2rust_list_node_std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_list_node_std_basic_string_char__;
    }
    pub unsafe fn emplace_back_46_int_char(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut libc::c_char;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char___Counting_std_basic_string_char___::__new_75_int_char ( LvalueRef::bind(this ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) , __base) as *mut std___cpp2rust_list_link   ;
            std_list_std_basic_string_char___Counting_std_basic_string_char___::__link(
                LvalueRef::bind(__object),
                _next,
                _link,
            )
        };
        return LvalueRef::bind(
            (std_list_std_basic_string_char___Counting_std_basic_string_char___::back_38(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    pub unsafe fn insert_52_const_class_std_basic_string_char__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut first: *const Vec<libc::c_char>,
        mut last: *const Vec<libc::c_char>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char___Counting_std_basic_string_char___::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_list_link   ;
                std_list_std_basic_string_char___Counting_std_basic_string_char___::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    unsafe fn __new_75_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        return __cpp2rust_new_node_54(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
    unsafe fn __new_75_int_char(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<libc::c_char>,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut libc::c_char;
        return __cpp2rust_new_node_55(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
impl Destructible for std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___Counting_std_basic_string_char___;
        std_list_std_basic_string_char___Counting_std_basic_string_char___::clear(LvalueRef::bind(
            this,
        ));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Vec<libc::c_char>),
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_basic_string_char__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Key, i32)>>) {
        let args = args.as_ptr() as *const (Key, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Key, i32)>) {
        let args = args.as_ptr() as *mut (Key, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Key, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(*args);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
pub unsafe fn __cpp2rust_tree_next_108(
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
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_109(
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
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_110(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_111(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_110(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_112(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_110(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_113(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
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
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_111(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_112(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_112(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_111(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Vec<libc::c_char>) {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___))
            .value as *mut (i32, Vec<libc::c_char>);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (i32, Vec<libc::c_char>);
    type Pointer = *mut (i32, Vec<libc::c_char>);
    type Reference = LvalueRef<(i32, Vec<libc::c_char>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (i32, Vec<libc::c_char>);
    type Pointer = *const (i32, Vec<libc::c_char>);
    type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const Vec<libc::c_char> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        return (&raw mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_basic_string_char__))
            .value as *mut Vec<libc::c_char>)
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Key, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_Key__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_Key__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Key, i32) {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_Key__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_Key__int__))
            .value as *mut (Key, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *mut (Key, i32);
    type Reference = LvalueRef<(Key, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *const (Key, i32);
    type Reference = LvalueRef<Const<(Key, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_108((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_114(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_115(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_116(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_117(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: Counting_std_pair_const_int__std_basic_string_char___,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(<Counting_std_pair_const_int__std_basic_string_char___ >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_82 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , value: RvalueRef<(i32, Vec<libc::c_char>) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let value =  value.as_ptr() as *mut (i32, Vec<libc::c_char>)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; __cpp2rust_delete_74 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; if   { let _a: *const Counting_std_pair_const_int__std_basic_string_char___  = & ( * this ) . allocator_ ; let _b: *const Counting_std_pair_const_int__std_basic_string_char___  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_87 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = & position ; temporary!(__tmp_12 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_114 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) }   } { 'for_body: { { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_13 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_109 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_113 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; { return { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_14, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_14 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_50 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr5arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 5] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_51 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (i32, Vec<libc::c_char>)  ; return __cpp2rust_new_node_52 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int_int_char ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, args_3: RvalueRef<libc::c_char >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut i32  ; let args_3 =  args_3.as_ptr() as *mut libc::c_char  ; return   { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_53 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , RvalueRef ::bind ( args_3 ) , ) }   ;
} unsafe fn __new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *const (i32, Vec<libc::c_char>)  ; return __cpp2rust_new_node_64 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut Counting_std_pair_const_int__std_basic_string_char___  = & mut ( * this ) . allocator_ ; let _other: *const Counting_std_pair_const_int__std_basic_string_char___  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_102 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const Counting_std_pair_const_int__std_basic_string_char___  = & ( * this ) . allocator_ ; let _b: *const Counting_std_pair_const_int__std_basic_string_char___  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_92 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut Counting_std_pair_const_int__std_basic_string_char___  = & mut ( * this ) . allocator_ ; let _other: *mut Counting_std_pair_const_int__std_basic_string_char___  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_97 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: Counting_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(<Counting_std_basic_string_char__ >::default() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const Vec<libc::c_char>  = (  * values   ).begin() ; let _last: *const Vec<libc::c_char>  = (  * values   ).end() ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::insert_43_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_85 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let value =  value.as_ptr() as *const Vec<libc::c_char>  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let value =  value.as_ptr() as *const Vec<libc::c_char>  ; { return { temporary!(__tmp_15: (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_15, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_15 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; __cpp2rust_delete_78 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; if   { let _a: *const Counting_std_basic_string_char__  = & ( * this ) . allocator_ ; let _b: *const Counting_std_basic_string_char__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_90 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_basic_string_char___true_  = & position ; temporary!(__tmp_16 = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_117 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__new_77_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  as *mut Vec<libc::c_char>) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_109 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_113 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; { return { temporary!(__tmp_17: (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_17, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_17 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; 'loop_: while   ( first ) != ( last )   { {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let args =  args.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_59 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_69 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut Counting_std_basic_string_char__  = & mut ( * this ) . allocator_ ; let _other: *const Counting_std_basic_string_char__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_105 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const Counting_std_basic_string_char__  = & ( * this ) . allocator_ ; let _b: *const Counting_std_basic_string_char__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_95 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut Counting_std_basic_string_char__  = & mut ( * this ) . allocator_ ; let _other: *mut Counting_std_basic_string_char__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_100 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_Key_,
    allocator_: Own_std_pair_const_Key__int__,
}
impl std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_Key_ >::default() ); (&raw mut (*this).allocator_).write(<Own_std_pair_const_Key__int__ >::default() ); std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_83 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Key >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let key =  key.as_ptr() as *const Key  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__lower_bound_81_struct_Key ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; __cpp2rust_delete_79 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; if   { let _a: *const Own_std_pair_const_Key__int__  = & ( * this ) . allocator_ ; let _b: *const Own_std_pair_const_Key__int__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_88 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_18: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_  = & position ; temporary!(__tmp_18 = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_115 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_18 ) , ) }   } { 'for_body: { { temporary!(__tmp_19: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_19 = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__  = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Key, i32) ) ) ) , ) ; std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Key >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Key__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Key__int__ ) ) . value ) , ) ).as_ptr() as *const Key   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let key =  key.as_ptr() as *const Key  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Key   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_109 ( parent , ) ;
} return if std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Key   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key   ) , LvalueRef ::bind (  (std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Key   ) , ) ) ;
;
;
__cpp2rust_tree_insert_113 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key   ) , ) ;
;
;
std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_Key__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; { return { temporary!(__tmp_20: (std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_20, std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_20 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_Key__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_Key__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__new_77_const_struct_std_pair_const_struct_Key__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_Key__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_Key__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_39_struct_Z_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_, bool) , value: RvalueRef<Z >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let value =  value.as_ptr() as *mut Z  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__  = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_Z ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_struct_Z ( this: LvalueRef<Const<Self>> , args: RvalueRef<Z >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let args =  args.as_ptr() as *mut Z  ; return __cpp2rust_new_node_60 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_struct_Key__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Key, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let args =  args.as_ptr() as *const (Key, i32)  ; return __cpp2rust_new_node_65 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_Key__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Key, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let args =  args.as_ptr() as *mut (Key, i32)  ; return __cpp2rust_new_node_66 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let key =  key.as_ptr() as *const Key  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Key   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut Own_std_pair_const_Key__int__  = & mut ( * this ) . allocator_ ; let _other: *const Own_std_pair_const_Key__int__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_103 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const Own_std_pair_const_Key__int__  = & ( * this ) . allocator_ ; let _b: *const Own_std_pair_const_Key__int__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_93 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut Own_std_pair_const_Key__int__  = & mut ( * this ) . allocator_ ; let _other: *mut Own_std_pair_const_Key__int__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_98 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_84 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_81 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_89 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_21: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_21 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_116 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_21 ) , ) }   } { 'for_body: { { temporary!(__tmp_22: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_22 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_109 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_113 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { return { temporary!(__tmp_23: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_23, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_23 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut i32  ; return   { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_62 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) }   ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_63 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_67 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_68 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_104 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_94 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_99 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char_____value_compare
{
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char_____value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_ , }
impl std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; return LvalueRef ::bind ( { temporary!(__tmp_24: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_24, std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_24 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn emplace_8_int_const_char__ref_arr5arr_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: RvalueRef<i32 >, value : *const [ libc::c_char ; 5] , ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::__try_emplace_18_int_const_char__ref_arr5arr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , value , ) ;
return ;
;
} pub unsafe fn try_emplace_11_int_char ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: RvalueRef<i32 >, args_1: RvalueRef<i32 >, args_2: RvalueRef<libc::c_char >, ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut libc::c_char  ; std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::__try_emplace_18_int_int_char ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
return ;
;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::__try_emplace_18_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_25: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  =   { temporary!(__tmp_25 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_25 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} unsafe fn __try_emplace_18_int_const_char__ref_arr5arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 5] , ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_26: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  =   { temporary!(__tmp_26 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr5arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_26 ) , RvalueRef ::bind ( key ) , args , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} unsafe fn __try_emplace_18_int_int_char ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: RvalueRef<i32 >, args_1: RvalueRef<i32 >, args_2: RvalueRef<libc::c_char >, ) { let this =  this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____  ; let key =  key.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut libc::c_char  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_27: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  =   { temporary!(__tmp_27 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut i32  = key ; let _args_2: *mut i32  = args_1 ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_int_int_char ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_27 ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( args_2 ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int____value_compare {
    compare_: std_less_Key_,
}
impl std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int____value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___ { pub __base : std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_ , }
impl std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___;
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___;
        std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_5(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        return LvalueRef::bind({
            temporary!(__tmp_28: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (  * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_28, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_28 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn emplace_9_long_int_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i64>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i64;
        let value = value.as_ptr() as *mut i32;
        {
            temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_29 = (*key) as i32);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( & mut __tmp_29 ) , RvalueRef ::bind ( value ) , )
            }
        };
        return;
    }
    pub unsafe fn emplace_9_char_int_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<libc::c_char>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut libc::c_char;
        let value = value.as_ptr() as *mut i32;
        {
            temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_30 = (*key) as i32);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( & mut __tmp_30 ) , RvalueRef ::bind ( value ) , )
            }
        };
        return;
    }
    pub unsafe fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_18_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_18_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        let args = args.as_ptr() as *mut i32;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_31: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  =   { temporary!(__tmp_31 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut i32  = key ; let _args_2: *mut i32  = args ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_31 ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
    unsafe fn __try_emplace_18_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        let key = key.as_ptr() as *mut i32;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_32: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  =   { temporary!(__tmp_32 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_32 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_ , }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___  ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___  ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>  ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, i32),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<(Key, i32)>) {
        let args = args.as_ptr() as *mut (Key, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Key, i32)>) {
        let args = args.as_ptr() as *mut (Key, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Key, i32),
}
pub unsafe fn __cpp2rust_next_bucket_count_118(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_119))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_120))[(first).wrapping_add(half)]
            as usize)
            < (n)
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if (first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_120))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ =   * this   ;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Vec<libc::c_char>, i32)>> {
        let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_  ;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_>
    {
        let this = this.as_ptr()
            as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_;
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ =   * this   ;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Key, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_Key__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_Key__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *mut (Key, i32);
    type Reference = LvalueRef<(Key, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *const (Key, i32);
    type Reference = LvalueRef<Const<(Key, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_121(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_122(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_123(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *mut (Key, i32);
    type Reference = LvalueRef<(Key, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_Key__int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_Key__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Key, i32);
    type Pointer = *const (Key, i32);
    type Reference = LvalueRef<Const<(Key, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_basic_string_char__,
    equal_: std_equal_to_std_basic_string_char__,
    allocator_: Counting_std_pair_const_std_basic_string_char___int__,
}
impl std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, allocator: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__ >>, ) { let hash =  hash.as_ptr() as *const std_hash_std_basic_string_char__  ; let equal =  equal.as_ptr() as *const std_equal_to_std_basic_string_char__  ; let allocator =  allocator.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(  * allocator   ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_86 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn erase_51 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let mut next : *mut std___cpp2rust_hash_link = ( * position . __link_ ) . next ;
;
;
  { let __object = ( this ) .cast_const() ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(__object) , _node , ) }   ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_52 ( this: LvalueRef<Self> , mut first : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ , mut last : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; 'loop_: while   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_  = & first ; operator_ne_121 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { { temporary!(__tmp_34: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_33: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_33, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __tmp_33, LvalueRef::bind(temporary!(__tmp_34 = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::erase_51 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut old_size : usize = ( * this ) . size_ ;
;
;
object!(range,  (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_)  , |range| std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::equal_range_64 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
  { let __object = this ; let _first: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::erase_52 ( LvalueRef::bind(__object) , _first , _last , ) }   ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn equal_range_64 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut first : *mut std___cpp2rust_hash_link =  base_ptr!(  { let _key: *const Vec<libc::c_char>  = key ; let _code: usize  = StringHash::hash( &( * key )  ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ;
;
;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, first ) ;
__v }  ,  { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__after_equal_92_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , first , ) ) ;
__v }  ) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link =   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ;
;
;
'loop_: while   ( ( * previous ) . next ) != ( link )   { previous = ( * previous ) . next ;
} let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( next ) .cast_const() , ) } else { bucket } ;
;
;
if   ( next_bucket ) != ( bucket )   { ( * ( * this ) . buckets_ . offset ( ( next_bucket ) as isize ) ) = previous ;
} if (   ( previous ) == (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   )   ) && (   ( ( next ).is_null() ) || (   ( next_bucket ) != ( bucket )   )   ) { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = std::ptr::null_mut() ;
} ( * previous ) . next = next ;
( * link ) . next = std::ptr::null_mut() ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; __cpp2rust_delete_77 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; if   { let _a: *const Counting_std_pair_const_std_basic_string_char___int__  = & ( * this ) . allocator_ ; let _b: *const Counting_std_pair_const_std_basic_string_char___int__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_91 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_35: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_35 = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_122 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_35 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_118 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let mut code : usize = StringHash::hash( &( * ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn emplace_49_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , args_0 : *const [ libc::c_char ; 2] , args_1: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let args_1 =  args_1.as_ptr() as *mut i32  ;   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_const_char__ref_arr2arr_int ( LvalueRef::bind(( this ) .cast_const() ) , args_0 , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_57 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_char__ref_arr2arr_int ( this: LvalueRef<Const<Self>> , args_0 : *const [ libc::c_char ; 2] , args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_58 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , args_0 , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_70 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_71 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __after_equal_92_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_link { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; 'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { link = ( * link ) . next ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut Counting_std_pair_const_std_basic_string_char___int__  = & mut ( * this ) . allocator_ ; let _other: *const Counting_std_pair_const_std_basic_string_char___int__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_106 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const Counting_std_pair_const_std_basic_string_char___int__  = & ( * this ) . allocator_ ; let _b: *const Counting_std_pair_const_std_basic_string_char___int__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_96 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut Counting_std_pair_const_std_basic_string_char___int__  = & mut ( * this ) . allocator_ ; let _other: *mut Counting_std_pair_const_std_basic_string_char___int__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_101 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: KeyHash,
    equal_: std_equal_to_Key_,
    allocator_: Own_std_pair_const_Key__int__,
}
impl std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<KeyHash >>, equal: LvalueRef<Const<std_equal_to_Key_ >>, allocator: LvalueRef<Const<Own_std_pair_const_Key__int__ >>, ) { let hash =  hash.as_ptr() as *const KeyHash  ; let equal =  equal.as_ptr() as *const std_equal_to_Key_  ; let allocator =  allocator.as_ptr() as *const Own_std_pair_const_Key__int__  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(  * allocator   ); std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_83 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; __cpp2rust_delete_80 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; if   { let _a: *const Own_std_pair_const_Key__int__  = & ( * this ) . allocator_ ; let _b: *const Own_std_pair_const_Key__int__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_88 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_36: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_  = & position ; temporary!(__tmp_36 = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_123 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_36 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__  = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_std_pair_const_struct_Key__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Key, i32) ) ) ) , ) ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Key >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Key__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_Key__int__ ) ) . value ) , ) ).as_ptr() as *const Key   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Key__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_Key__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_118 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let mut code : usize = KeyHash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__find_91_struct_Key ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_Key__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Key   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Key__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Key__int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_std_pair_const_struct_Key__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Key__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Key__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn insert_43_struct_Z_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_, bool) , value: RvalueRef<Z >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let value =  value.as_ptr() as *mut Z  ;   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__  = std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__new_77_struct_Z ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_struct_Z ( this: LvalueRef<Const<Self>> , args: RvalueRef<Z >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let args =  args.as_ptr() as *mut Z  ; return __cpp2rust_new_node_61 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_Key__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Key, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let args =  args.as_ptr() as *mut (Key, i32)  ; return __cpp2rust_new_node_72 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_Key__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Key, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let args =  args.as_ptr() as *mut (Key, i32)  ; return __cpp2rust_new_node_73 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_struct_Key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Key >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let key =  key.as_ptr() as *const Key  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_Key__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_Key__int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_Key_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Key   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut Own_std_pair_const_Key__int__  = & mut ( * this ) . allocator_ ; let _other: *const Own_std_pair_const_Key__int__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_103 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const Own_std_pair_const_Key__int__  = & ( * this ) . allocator_ ; let _b: *const Own_std_pair_const_Key__int__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_93 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut Own_std_pair_const_Key__int__  = & mut ( * this ) . allocator_ ; let _other: *mut Own_std_pair_const_Key__int__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_98 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_119: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_120: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
    [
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
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_ , }
impl std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_37: std_hash_std_basic_string_char__ = ZeroInitialization::zero_init());temporary!(__tmp_38: std_equal_to_std_basic_string_char__ = ZeroInitialization::zero_init());temporary!(__tmp_39: Counting_std_pair_const_std_basic_string_char___int__ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_37 = <std_hash_std_basic_string_char__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_38 = <std_equal_to_std_basic_string_char__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_39 = <Counting_std_pair_const_std_basic_string_char___int__ >::default() ) )) } ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut code : usize = StringHash::hash( &( * key )  ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_40: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_40 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_40 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___ { pub __base : std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_ , }
impl std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            temporary!(__tmp_41: KeyHash = ZeroInitialization::zero_init());
            temporary!(__tmp_42: std_equal_to_Key_ = ZeroInitialization::zero_init());
            temporary!(__tmp_43: Own_std_pair_const_Key__int__ = ZeroInitialization::zero_init());
            std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_41 = <KeyHash >::default() ) ), LvalueRef::bind(temporary!(__tmp_42 = <std_equal_to_Key_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_43 = <Own_std_pair_const_Key__int__ >::default() ) ))
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___  ;
        std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___  ;
        std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
pub static mut made_124: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut gone_125: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std_pair_const_int__std_basic_string_char___ {
    __empty: EmptyObject,
}
impl Counting_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut (i32, Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut Counting_std_pair_const_int__std_basic_string_char___;
        return {
            temporary!(__tmp_44: CxxAllocator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            <CxxAllocator<(i32, Vec<libc::c_char>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_44 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Counting_std_pair_const_int__std_basic_string_char___;
        {
            temporary!(__tmp_45: CxxAllocator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            <CxxAllocator<(i32, Vec<libc::c_char>)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_45 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl Counting_std_basic_string_char__ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut Counting_std_basic_string_char__;
        return {
            temporary!(__tmp_46: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_46 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut Vec<libc::c_char>, mut n: usize) {
        let this = this.as_ptr() as *mut Counting_std_basic_string_char__;
        {
            temporary!(__tmp_47: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_47 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std_pair_const_std_basic_string_char___int__ {
    __empty: EmptyObject,
}
impl Counting_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut (Vec<libc::c_char>, i32) {
        let this = this.as_ptr() as *mut Counting_std_pair_const_std_basic_string_char___int__;
        return {
            temporary!(__tmp_48: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
            <CxxAllocator<(Vec<libc::c_char>, i32)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_48 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut (Vec<libc::c_char>, i32),
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Counting_std_pair_const_std_basic_string_char___int__;
        {
            temporary!(__tmp_49: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
            <CxxAllocator<(Vec<libc::c_char>, i32)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_49 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
}
impl Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: LvalueRef<Const<Counting_std_pair_const_int__std_basic_string_char___>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Counting_std_pair_const_int__std_basic_string_char___;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____ {
    __empty: EmptyObject,
}
impl Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        return {
            temporary!(__tmp_50: CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > as Cpp17Allocator>::allocate((temporary!(__tmp_50 = CxxAllocator::zero_init() )).bind_lvalue(),  n  )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
        mut n: usize,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        {
            temporary!(__tmp_51: CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > as Cpp17Allocator>::deallocate((temporary!(__tmp_51 = CxxAllocator::zero_init() )).bind_lvalue(),  p  ,  n  )
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple__(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_int_refref_>,
        args_3: RvalueRef<std_tuple__>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        let args_1 = args_1.as_ptr() as *const std_piecewise_construct_t;
        let args_2 = args_2.as_ptr() as *mut std_tuple_int_refref_;
        let args_3 = args_3.as_ptr() as *mut std_tuple__;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(i32, Vec<libc::c_char>)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (i32, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            pair_construct_126(
                __p,
                *args_1,
                {
                    let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
                    std_tuple_int_refref_::constructor_5(&raw mut __v, RvalueRef::bind(args_2));
                    __v
                },
                *args_3,
            );
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_const_char__ref_arr5arr_(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_int_refref_>,
        args_3: RvalueRef<std_tuple_const_char__ref_arr5arr_>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        let args_1 = args_1.as_ptr() as *const std_piecewise_construct_t;
        let args_2 = args_2.as_ptr() as *mut std_tuple_int_refref_;
        let args_3 = args_3.as_ptr() as *mut std_tuple_const_char__ref_arr5arr_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(i32, Vec<libc::c_char>)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (i32, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            pair_construct_127(
                __p,
                *args_1,
                {
                    let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
                    std_tuple_int_refref_::constructor_5(&raw mut __v, RvalueRef::bind(args_2));
                    __v
                },
                *args_3,
            );
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____struct_std_pair_const_int__class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
        args: RvalueRef<(i32, Vec<libc::c_char>)>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(i32, Vec<libc::c_char>)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (i32, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            move_keyed_pair(__p, (args).bind_rvalue());
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_int_refref_>,
        args_3: RvalueRef<std_tuple_int_refref__char_refref_>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        let args_1 = args_1.as_ptr() as *const std_piecewise_construct_t;
        let args_2 = args_2.as_ptr() as *mut std_tuple_int_refref_;
        let args_3 = args_3.as_ptr() as *mut std_tuple_int_refref__char_refref_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(i32, Vec<libc::c_char>)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (i32, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            pair_construct_128(
                __p,
                *args_1,
                {
                    let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
                    std_tuple_int_refref_::constructor_5(&raw mut __v, RvalueRef::bind(args_2));
                    __v
                },
                {
                    let mut __v: std_tuple_int_refref__char_refref_ =
                        ZeroInitialization::zero_init();
                    std_tuple_int_refref__char_refref_::constructor_5(
                        &raw mut __v,
                        RvalueRef::bind(args_3),
                    );
                    __v
                },
            );
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_int__class_std_basic_string_char____const_struct_std_pair_const_int__class_std_basic_string_char____ref(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
        args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(i32, Vec<libc::c_char>)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (i32, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            Constructor::construct(__p, ((args).bind_lvalue_const(),));
            __p
        };
    }
    pub unsafe fn destroy_6_struct_std_pair_const_int__class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut p: *mut (i32, Vec<libc::c_char>),
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gone_125)).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    }
}
impl Counting_std___cpp2rust_list_node_std_basic_string_char___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: LvalueRef<Const<Counting_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Counting_std_basic_string_char__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std___cpp2rust_list_node_std_basic_string_char___ {
    __empty: EmptyObject,
}
impl Counting_std___cpp2rust_list_node_std_basic_string_char___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
        return {
            temporary!(__tmp_52: CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__ > as Cpp17Allocator>::allocate((temporary!(__tmp_52 = CxxAllocator::zero_init() )).bind_lvalue(),  n  )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_list_node_std_basic_string_char__,
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
        {
            temporary!(__tmp_53: CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_list_node_std_basic_string_char__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_53 = CxxAllocator::zero_init() )).bind_lvalue(),  p  ,  n  )
        };
    }
    pub unsafe fn construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<Vec<libc::c_char>>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        };
    }
    pub unsafe fn construct_5_class_std_basic_string_char__int_char(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<libc::c_char>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
        let args_1 = args_1.as_ptr() as *mut i32;
        let args_2 = args_2.as_ptr() as *mut libc::c_char;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<Vec<libc::c_char>>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(
                vec![*args_2; ((*args_1) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        };
    }
    pub unsafe fn destroy_6_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gone_125)).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    }
}
impl Counting_std___cpp2rust_forward_node_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, _a0: LvalueRef<Const<Counting_int_>>) {
        let _a0 = _a0.as_ptr() as *const Counting_int_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std___cpp2rust_forward_node_int__ {
    __empty: EmptyObject,
}
impl Counting_std___cpp2rust_forward_node_int__ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
        return {
            temporary!(__tmp_54: CxxAllocator<std___cpp2rust_forward_node_int_> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_forward_node_int_> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_54 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_forward_node_int_,
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
        {
            temporary!(__tmp_55: CxxAllocator<std___cpp2rust_forward_node_int_> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_forward_node_int_> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_55 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
    pub unsafe fn construct_5_int_const_int_ref(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
        let args = args.as_ptr() as *const i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<i32>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write(*args);
            __p
        };
    }
    pub unsafe fn destroy_6_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gone_125)).prefix_inc();
    }
}
impl Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: LvalueRef<Const<Counting_std_pair_const_std_basic_string_char___int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Counting_std_pair_const_std_basic_string_char___int__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___ {
    __empty: EmptyObject,
}
impl Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        return {
            temporary!(__tmp_56: CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > as Cpp17Allocator>::allocate((temporary!(__tmp_56 = CxxAllocator::zero_init() )).bind_lvalue(),  n  )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
        mut n: usize,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        {
            temporary!(__tmp_57: CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_57 = CxxAllocator::zero_init() )).bind_lvalue(),  p  ,  n  )
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_class_std_basic_string_char__refref__class_std_tuple__(
        this: LvalueRef<Self>,
        mut p: *mut (Vec<libc::c_char>, i32),
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_std_basic_string_char__refref_>,
        args_3: RvalueRef<std_tuple__>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        let args_1 = args_1.as_ptr() as *const std_piecewise_construct_t;
        let args_2 = args_2.as_ptr() as *mut std_tuple_std_basic_string_char__refref_;
        let args_3 = args_3.as_ptr() as *mut std_tuple__;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(Vec<libc::c_char>, i32)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (Vec<libc::c_char>, i32) = (p as *mut ::libc::c_void).cast();
            pair_construct_129(
                __p,
                *args_1,
                {
                    let mut __v: std_tuple_std_basic_string_char__refref_ =
                        ZeroInitialization::zero_init();
                    std_tuple_std_basic_string_char__refref_::constructor_5(
                        &raw mut __v,
                        RvalueRef::bind(args_2),
                    );
                    __v
                },
                *args_3,
            );
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__const_char__ref_arr2arr_int(
        this: LvalueRef<Self>,
        mut p: *mut (Vec<libc::c_char>, i32),
        args_1: *const [libc::c_char; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        let args_2 = args_2.as_ptr() as *mut i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(Vec<libc::c_char>, i32)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (Vec<libc::c_char>, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((
                {
                    let mut __tmp_58 = { (*args_1).as_ptr() };
                    std::slice::from_raw_parts(
                        __tmp_58,
                        (0..).take_while(|&i| *(__tmp_58).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                },
                *args_2,
            ));
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int__ref(
        this: LvalueRef<Self>,
        mut p: *mut (Vec<libc::c_char>, i32),
        args: LvalueRef<(Vec<libc::c_char>, i32)>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(Vec<libc::c_char>, i32)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (Vec<libc::c_char>, i32) = (p as *mut ::libc::c_void).cast();
            Constructor::construct(__p, ((args).bind_lvalue_const(),));
            __p
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_class_std_basic_string_char___int__struct_std_pair_const_class_std_basic_string_char___int_(
        this: LvalueRef<Self>,
        mut p: *mut (Vec<libc::c_char>, i32),
        args: RvalueRef<(Vec<libc::c_char>, i32)>,
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<(Vec<libc::c_char>, i32)>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut (Vec<libc::c_char>, i32) = (p as *mut ::libc::c_void).cast();
            move_keyed_pair(__p, (args).bind_rvalue());
            __p
        };
    }
    pub unsafe fn destroy_6_struct_std_pair_const_class_std_basic_string_char___int_(
        this: LvalueRef<Self>,
        mut p: *mut (Vec<libc::c_char>, i32),
    ) {
        let this = this.as_ptr()
            as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gone_125)).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    }
}
impl Counting_std___cpp2rust_tree_node_std_basic_string_char___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: LvalueRef<Const<Counting_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Counting_std_basic_string_char__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Counting_std___cpp2rust_tree_node_std_basic_string_char___ {
    __empty: EmptyObject,
}
impl Counting_std___cpp2rust_tree_node_std_basic_string_char___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
        return {
            temporary!(__tmp_59: CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__ > as Cpp17Allocator>::allocate((temporary!(__tmp_59 = CxxAllocator::zero_init() )).bind_lvalue(),  n  )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_tree_node_std_basic_string_char__,
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
        {
            temporary!(__tmp_60: CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_basic_string_char__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_60 = CxxAllocator::zero_init() )).bind_lvalue(),  p  ,  n  )
        };
    }
    pub unsafe fn construct_5_class_std_basic_string_char__const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<Vec<libc::c_char>>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        };
    }
    pub unsafe fn construct_5_class_std_basic_string_char__class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_124)).prefix_inc();
        const _: () = assert!(
            (::std::mem::size_of::<Vec<libc::c_char>>()) <= (40_usize),
            "sizeof(U) <= 40"
        );;
        {
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        };
    }
    pub unsafe fn destroy_6_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gone_125)).prefix_inc();
        Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Key {
    pub key: i32,
}
impl Key {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, r: LvalueRef<Const<Key>>) -> bool {
        let this = this.as_ptr() as *const Key;
        let r = r.as_ptr() as *const Key;
        return ((*this).key) < ((*r).key);
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, r: LvalueRef<Const<Key>>) -> bool {
        let this = this.as_ptr() as *const Key;
        let r = r.as_ptr() as *const Key;
        return ((*this).key) == ((*r).key);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct KeyHash {
    __empty: EmptyObject,
}
impl KeyHash {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, k: LvalueRef<Const<Key>>) -> usize {
        let this = this.as_ptr() as *const KeyHash;
        let k = k.as_ptr() as *const Key;
        return (*k).key as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Z {
    pub z: i32,
}
impl Z {
    pub unsafe fn to_Key_i32(this: LvalueRef<Const<Self>>, __return: *mut (Key, i32)) {
        let this = this.as_ptr() as *const Z;
        __return.write((Key { key: (*this).z }, 0));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Own_std_pair_const_Key__int__ {
    __empty: EmptyObject,
}
impl Own_std_pair_const_Key__int__ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut (Key, i32) {
        let this = this.as_ptr() as *mut Own_std_pair_const_Key__int__;
        return {
            temporary!(__tmp_61: CxxAllocator<(Key, i32)> = ZeroInitialization::zero_init());
            <CxxAllocator<(Key, i32)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_61 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut (Key, i32), mut n: usize) {
        let this = this.as_ptr() as *mut Own_std_pair_const_Key__int__;
        {
            temporary!(__tmp_62: CxxAllocator<(Key, i32)> = ZeroInitialization::zero_init());
            <CxxAllocator<(Key, i32)> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_62 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
}
impl Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Own_std_pair_const_Key__int__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ {
    __empty: EmptyObject,
}
impl Own_std___cpp2rust_tree_node_std_pair_const_Key__int___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ {
        let this = this.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
        return {
            temporary!(__tmp_63: CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__ > as Cpp17Allocator>::allocate((temporary!(__tmp_63 = CxxAllocator::zero_init() )).bind_lvalue(),  n  )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
        {
            temporary!(__tmp_64: CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_tree_node_std_pair_const_Key__int__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_64 = CxxAllocator::zero_init() )).bind_lvalue(),  p  ,  n  )
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_struct_Key__int_(
        this: LvalueRef<Self>,
        mut p: *mut (Key, i32),
        z: LvalueRef<Const<Z>>,
    ) {
        let this = this.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
        let z = z.as_ptr() as *const Z;
        {
            let __p: *mut (Key, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((
                Key {
                    key: (((*z).z) + (1)),
                },
                0,
            ));
            __p
        };
    }
}
impl Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: LvalueRef<Const<Own_std_pair_const_Key__int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Own_std_pair_const_Key__int__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ {
    __empty: EmptyObject,
}
impl Own_std___cpp2rust_hash_node_std_pair_const_Key__int___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ {
        let this = this.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
        return {
            temporary!(__tmp_65: CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__ > as Cpp17Allocator>::allocate((temporary!(__tmp_65 = CxxAllocator::zero_init() )).bind_lvalue(),  n  )
        };
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
        mut n: usize,
    ) {
        let this = this.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
        {
            temporary!(__tmp_66: CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__> = ZeroInitialization::zero_init());
            <CxxAllocator<std___cpp2rust_hash_node_std_pair_const_Key__int__ > as Cpp17Allocator>::deallocate((temporary!(__tmp_66 = CxxAllocator::zero_init() )).bind_lvalue(),  p  ,  n  )
        };
    }
    pub unsafe fn construct_5_struct_std_pair_const_struct_Key__int_(
        this: LvalueRef<Self>,
        mut p: *mut (Key, i32),
        z: LvalueRef<Const<Z>>,
    ) {
        let this = this.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
        let z = z.as_ptr() as *const Z;
        {
            let __p: *mut (Key, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((
                Key {
                    key: (((*z).z) + (1)),
                },
                0,
            ));
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub m: i32,
}
pub static mut point_130: std::cell::LazyCell<Point> =
    std::cell::LazyCell::new(|| unsafe { Point { m: 7 } });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Proxy_pointer {
    pub value: *mut Point,
}
impl Proxy_pointer {
    pub unsafe fn constructor_1(this: *mut Self, v: LvalueRef<Point>) {
        let v = v.as_ptr() as *mut Point;
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Point {
        let this = this.as_ptr() as *const Proxy_pointer;
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Proxy {
    __empty: EmptyObject,
}
impl Proxy {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = this.as_ptr() as *const Proxy;
        return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut point_130)));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> Proxy_pointer {
        let this = this.as_ptr() as *const Proxy;
        return {
            let mut __v: Proxy_pointer = ZeroInitialization::zero_init();
            Proxy_pointer::constructor_1(
                &raw mut __v,
                LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut point_130))),
            );
            __v
        };
    }
    pub unsafe fn operator_dec(this: LvalueRef<Self>) -> LvalueRef<Proxy> {
        let this = this.as_ptr() as *mut Proxy;
        return LvalueRef::bind(&mut (*this));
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
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(m, std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::constructor_1());
        {
            temporary!(__tmp_68: i32 = ZeroInitialization::zero_init());
            match ( ((  { temporary!(__tmp_68 = 3 ); std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_68 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_67,) => { {let mut __s = ::std::slice::from_raw_parts( c"three" .as_ptr()  , libc::strlen( c"three" .as_ptr()  )).to_vec(); __s.push(0); (  * __tmp_67   ) = __s;} } }
        };
        {
            temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();
                {
                    temporary!(__tmp_69 = 4);
                    std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::emplace_8_int_const_char__ref_arr5arr_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_69 ) , & std::mem::transmute(*b"four\0") , )
                };
            }
        };
        {
            temporary!(__tmp_70: (i32, Vec<libc::c_char>) = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();
                {
                    temporary!(
                        __tmp_70 = (
                            5,
                            std::slice::from_raw_parts(
                                c"five".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"five".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )
                    );
                    std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::insert_38 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_70 ) , )
                };
            }
        };
        {
            temporary!(__tmp_71: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_72: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_73: libc::c_char = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();
                {
                    temporary!(__tmp_71 = 6);
                    temporary!(__tmp_72 = 3);
                    temporary!(__tmp_73 = 'x' as libc::c_char);
                    std_map_int__std_basic_string_char___std_less_int___Counting_std_pair_const_int__std_basic_string_char____::try_emplace_11_int_char ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_71 ) , RvalueRef ::bind ( & mut __tmp_72 ) , RvalueRef ::bind ( & mut __tmp_73 ) , )
                };
            }
        };
        {
            let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
            let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___Counting_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
            'loop_: while {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = & __begin1 ;
                operator_ne_114(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            } {
                'for_body: {
                    let e : *mut (i32, Vec<libc::c_char>) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ;
                    libc::printf(
                        c"%d %s ".as_ptr() as *const libc::c_char,
                        (*e).0,
                        ((*e).1).as_ptr(),
                    );
                }
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
            }
        }
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            *std::cell::LazyCell::force_mut(&mut *&raw mut made_124),
            *std::cell::LazyCell::force_mut(&mut *&raw mut gone_125),
        );
        object!(
            l,
            std_list_std_basic_string_char___Counting_std_basic_string_char___,
            |l| {
                temporary!(__tmp_75: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
                temporary!(__tmp_74: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_76: Counting_std_basic_string_char__ = ZeroInitialization::zero_init());
                std_list_std_basic_string_char___Counting_std_basic_string_char___::constructor_6(
                    l,
                    ParameterObject::bind(temporary!(
                        __tmp_74 = CxxInitializerList::new(
                            temporary!(
                                __tmp_75 = [
                                    std::slice::from_raw_parts(
                                        c"a".as_ptr(),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        c"b".as_ptr(),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ]
                            ) as *const Vec<libc::c_char>,
                            2
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_76 = <Counting_std_basic_string_char__>::default()
                    )),
                )
            }
        );
        {
            temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_78: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_77 = 3);
                temporary!(__tmp_78 = 'c' as libc::c_char);
                std_list_std_basic_string_char___Counting_std_basic_string_char___::emplace_back_46_int_char ( LvalueRef::bind(&raw mut l ) , RvalueRef ::bind ( & mut __tmp_77 ) , RvalueRef ::bind ( & mut __tmp_78 ) , )
            }
        };
        std_list_std_basic_string_char___Counting_std_basic_string_char___::pop_front(
            LvalueRef::bind(&raw mut l),
        );
        object!(f, std_forward_list_int__Counting_int__, |f| {
            temporary!(__tmp_80: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_79: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_81: Counting_int_ = ZeroInitialization::zero_init());
            std_forward_list_int__Counting_int__::constructor_6(
                f,
                ParameterObject::bind(temporary!(
                    __tmp_79 =
                        CxxInitializerList::new(temporary!(__tmp_80 = [1, 2, 3,]) as *const i32, 3)
                )),
                LvalueRef::bind(temporary!(__tmp_81 = <Counting_int_>::default())),
            )
        });
        std_forward_list_int__Counting_int__::pop_front(LvalueRef::bind(&raw mut f));
        libc::printf(
            c"%s %d %d %d\n".as_ptr() as *const libc::c_char,
            (*((std_list_std_basic_string_char___Counting_std_basic_string_char___::back_38(
                LvalueRef::bind(&raw mut l),
            ))
            .as_ptr() as *mut Vec<libc::c_char>))
                .as_ptr(),
            *((std_forward_list_int__Counting_int__::front_30(LvalueRef::bind(&raw mut f))).as_ptr()
                as *mut i32),
            *std::cell::LazyCell::force_mut(&mut *&raw mut made_124),
            *std::cell::LazyCell::force_mut(&mut *&raw mut gone_125),
        );
        object!(u, std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___::constructor_1());
        {
            temporary!(__tmp_82: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ( * ((  { temporary!(__tmp_82 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_82 ) , ) }   ).as_ptr() as *mut i32 ) ) = 4
        };
        {
            temporary!(__tmp_83: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool)  = ZeroInitialization::zero_init();
                {
                    temporary!(__tmp_83 = 2);
                    std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::emplace_49_const_char__ref_arr2arr_int ( LvalueRef::bind(&raw mut u . __base ) , &raw mut __v , & std::mem::transmute(*b"j\0") , RvalueRef ::bind ( & mut __tmp_83 ) , )
                };
            }
        };
        {
            temporary!(__tmp_84: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_84 = std::slice::from_raw_parts(
                        c"k".as_ptr(),
                        (0..).take_while(|&i| *(c"k".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::erase_53 ( LvalueRef::bind(&raw mut u . __base ) , LvalueRef ::bind ( & mut __tmp_84 ) , )
            }
        };
        object!(s,  std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___  , |s| { temporary!(__tmp_86: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_85: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_set_std_basic_string_char___std_less_std_basic_string_char____Counting_std_basic_string_char___::constructor_11(s, ParameterObject::bind(temporary!(__tmp_85 = CxxInitializerList::new(  temporary!(__tmp_86 = [ std::slice::from_raw_parts( c"q" .as_ptr()  , (0..).take_while(|&i| *(c"q" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"p" .as_ptr()  , (0..).take_while(|&i| *(c"p" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"q" .as_ptr()  , (0..).take_while(|&i| *(c"q" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 3) )) )  });
        {
            temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_88: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = ZeroInitialization::zero_init());
            libc:: printf ( c"%zu %d %s %d %d\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int____true_::size ( LvalueRef::bind(&raw const u . __base ) , )   ,     * ((  { temporary!(__tmp_87 = std::slice::from_raw_parts( c"j" .as_ptr()  , (0..).take_while(|&i| *(c"j" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____Counting_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_87 ) , ) }   ).as_ptr() as *mut i32 )     ,   (  * std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_88 = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____Counting_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ) ) ) ) , )   ).as_ptr()   ,    *std::cell::LazyCell::force_mut(&mut *&raw mut made_124)    ,    *std::cell::LazyCell::force_mut(&mut *&raw mut gone_125)    , )
        };
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_124))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut gone_125))) as i32,
    );
    object!(
        m,
        std_map_Key__int__std_less_Key___Own_std_pair_const_Key__int___::constructor_1()
    );
    {
        temporary!(__tmp_89: Z = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_89 = Z { z: 0 });
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::insert_39_struct_Z_0 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_89 ) , )
            };
        }
    };
    {
        temporary!(__tmp_90: Z = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_90 = Z { z: 0 });
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::insert_39_struct_Z_0 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_90 ) , )
            };
        }
    };
    {
        temporary!(__tmp_91: Z = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_91 = Z { z: 1 });
                std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::insert_39_struct_Z_0 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_91 ) , )
            };
        }
    };
    object!(u, std_unordered_map_Key__int__KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int___::constructor_1());
    {
        temporary!(__tmp_92: Z = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_92 = Z { z: 0 });
                std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::insert_43_struct_Z_0 ( LvalueRef::bind(&raw mut u . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_92 ) , )
            };
        }
    };
    {
        temporary!(__tmp_93: Z = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_93 = Z { z: 2 });
                std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::insert_43_struct_Z_0 ( LvalueRef::bind(&raw mut u . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_93 ) , )
            };
        }
    };
    {
        temporary!(__tmp_94: std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %d %zu\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::size ( LvalueRef::bind(&raw const m . __base ) , )   ,   (  * std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_94 = std___cpp2rust_tree_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___std_less_Key___Own_std_pair_const_Key__int____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , )   ).0 . key   ,   std___cpp2rust_hash_table_Key__std_pair_const_Key__int___std___cpp2rust_key_of_map_Key__int___KeyHash__std_equal_to_Key___Own_std_pair_const_Key__int____true_::size ( LvalueRef::bind(&raw const u . __base ) , )   , )
    };
    let mut r: std_reverse_iterator_Proxy_ = <std_reverse_iterator_Proxy_>::default();
    {
        temporary!(__tmp_95: Proxy_pointer = ZeroInitialization::zero_init());
        temporary!(__tmp_96: Proxy_pointer = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*Proxy_pointer::operator_arrow(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_95 =
                        std_reverse_iterator_Proxy_::operator_arrow(LvalueRef::bind(&raw const r),)
                ))),
            )))
            .m,
            ((&mut (*Proxy_pointer::operator_arrow(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_96 =
                        std_reverse_iterator_Proxy_::operator_arrow(LvalueRef::bind(&raw const r),)
                ))),
            )))
            .m as *mut i32)
                == (&mut (*((std_reverse_iterator_Proxy_::operator_deref(LvalueRef::bind(
                    &raw const r,
                )))
                .as_ptr() as *mut Point))
                    .m as *mut i32)) as i32,
        )
    };
    object!(
        n,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        temporary!(__tmp_97: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_98: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_97 = 2_i64);
                temporary!(__tmp_98 = 3);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_9_long_int_0 ( LvalueRef::bind(&raw mut n ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_97 ) , RvalueRef ::bind ( & mut __tmp_98 ) , )
            };
        }
    };
    {
        temporary!(__tmp_99: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_100: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_99 = '\x02' as libc::c_char);
                temporary!(__tmp_100 = 4);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_9_char_int_0 ( LvalueRef::bind(&raw mut n ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_99 ) , RvalueRef ::bind ( & mut __tmp_100 ) , )
            };
        }
    };
    {
        temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %d\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const n . __base ) , )   ,     * ((  { temporary!(__tmp_101 = 2 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_5 ( LvalueRef::bind(&raw mut n ) , RvalueRef ::bind ( & mut __tmp_101 ) , ) }   ).as_ptr() as *mut i32 )     , )
    };
    0
}
pub unsafe fn allocator_traits_allocate_16(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    return Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_allocate_18(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut size: usize,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
    return Counting_std___cpp2rust_list_node_std_basic_string_char___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_20(
    allocator: LvalueRef<Counting_std___cpp2rust_forward_node_int__>,
    mut size: usize,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = allocator.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
    return Counting_std___cpp2rust_forward_node_int__::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_22(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut size: usize,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
    return Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_allocate_24(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
    return Counting_std___cpp2rust_tree_node_std_basic_string_char___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_26(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_pair_const_Key__int__ {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
    return Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_28(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut size: usize,
) -> *mut std___cpp2rust_hash_node_std_pair_const_Key__int__ {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
    return Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_17(
    allocator: LvalueRef<
        Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____,
    >,
    mut pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    mut size: usize,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____;
    Counting_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char____::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_19(
    allocator: LvalueRef<Counting_std___cpp2rust_list_node_std_basic_string_char___>,
    mut pointer: *mut std___cpp2rust_list_node_std_basic_string_char__,
    mut size: usize,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_list_node_std_basic_string_char___;
    Counting_std___cpp2rust_list_node_std_basic_string_char___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_21(
    allocator: LvalueRef<Counting_std___cpp2rust_forward_node_int__>,
    mut pointer: *mut std___cpp2rust_forward_node_int_,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut Counting_std___cpp2rust_forward_node_int__;
    Counting_std___cpp2rust_forward_node_int__::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_23(
    allocator: LvalueRef<
        Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___,
    >,
    mut pointer: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    mut size: usize,
) {
    let allocator = allocator.as_ptr()
        as *mut Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___;
    Counting_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_25(
    allocator: LvalueRef<Counting_std___cpp2rust_tree_node_std_basic_string_char___>,
    mut pointer: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    mut size: usize,
) {
    let allocator =
        allocator.as_ptr() as *mut Counting_std___cpp2rust_tree_node_std_basic_string_char___;
    Counting_std___cpp2rust_tree_node_std_basic_string_char___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_27(
    allocator: LvalueRef<Own_std___cpp2rust_tree_node_std_pair_const_Key__int___>,
    mut pointer: *mut std___cpp2rust_tree_node_std_pair_const_Key__int__,
    mut size: usize,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_tree_node_std_pair_const_Key__int___;
    Own_std___cpp2rust_tree_node_std_pair_const_Key__int___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_29(
    allocator: LvalueRef<Own_std___cpp2rust_hash_node_std_pair_const_Key__int___>,
    mut pointer: *mut std___cpp2rust_hash_node_std_pair_const_Key__int__,
    mut size: usize,
) {
    let allocator =
        allocator.as_ptr() as *mut Own_std___cpp2rust_hash_node_std_pair_const_Key__int___;
    Own_std___cpp2rust_hash_node_std_pair_const_Key__int___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0__1_ {
    __empty: EmptyObject,
}
pub unsafe fn pair_piecewise_131(
    __return: *mut (i32, Vec<libc::c_char>),
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple__>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes__,
) {
    let first = first.as_ptr() as *mut std_tuple_int_refref_;
    let second = second.as_ptr() as *mut std_tuple__;
    {
        (&raw mut (*__return).0).write(*((get_6(LvalueRef::bind(first))).as_ptr() as *mut i32));
        (&raw mut (*__return).1).write(vec![0]);
    };
    return;
}
pub unsafe fn pair_piecewise_132(
    __return: *mut (i32, Vec<libc::c_char>),
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_const_char__ref_arr5arr_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0_,
) {
    let first = first.as_ptr() as *mut std_tuple_int_refref_;
    let second = second.as_ptr() as *mut std_tuple_const_char__ref_arr5arr_;
    {
        (&raw mut (*__return).0).write(*((get_6(LvalueRef::bind(first))).as_ptr() as *mut i32));
        (&raw mut (*__return).1).write({
            let mut __tmp_102 = { (*get_7(LvalueRef::bind(second))).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_102,
                (0..).take_while(|&i| *(__tmp_102).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    };
    return;
}
pub unsafe fn pair_piecewise_133(
    __return: *mut (i32, Vec<libc::c_char>),
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_int_refref__char_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = first.as_ptr() as *mut std_tuple_int_refref_;
    let second = second.as_ptr() as *mut std_tuple_int_refref__char_refref_;
    {
        (&raw mut (*__return).0).write(*((get_6(LvalueRef::bind(first))).as_ptr() as *mut i32));
        (&raw mut (*__return).1).write({
            let mut __tmp_103 =
                { (*((get_8(LvalueRef::bind(second))).as_ptr() as *mut i32)) as usize };
            vec![
                *((get_9(LvalueRef::bind(second),)).as_ptr() as *mut libc::c_char);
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
pub unsafe fn pair_piecewise_134(
    __return: *mut (Vec<libc::c_char>, i32),
    first: LvalueRef<std_tuple_std_basic_string_char__refref_>,
    second: LvalueRef<std_tuple__>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes__,
) {
    let first = first.as_ptr() as *mut std_tuple_std_basic_string_char__refref_;
    let second = second.as_ptr() as *mut std_tuple__;
    {
        (&raw mut (*__return).0).write(std::mem::replace(
            &mut (*((get_10(LvalueRef::bind(first))).as_ptr() as *mut Vec<libc::c_char>)),
            vec![0],
        ));
        (&raw mut (*__return).1).write(0_i32);
    };
    return;
}
pub unsafe fn pair_construct_126(
    __return: *mut (i32, Vec<libc::c_char>),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref_,
    mut second: std_tuple__,
) {
    pair_piecewise_131(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes__>::default(),
    );
    return;
}
pub unsafe fn pair_construct_127(
    __return: *mut (i32, Vec<libc::c_char>),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref_,
    mut second: std_tuple_const_char__ref_arr5arr_,
) {
    pair_piecewise_132(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes_0_>::default(),
    );
    return;
}
pub unsafe fn pair_construct_128(
    __return: *mut (i32, Vec<libc::c_char>),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref_,
    mut second: std_tuple_int_refref__char_refref_,
) {
    pair_piecewise_133(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes_0__1_>::default(),
    );
    return;
}
pub unsafe fn pair_construct_129(
    __return: *mut (Vec<libc::c_char>, i32),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_std_basic_string_char__refref_,
    mut second: std_tuple__,
) {
    pair_piecewise_134(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes__>::default(),
    );
    return;
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(i32, Vec<libc::c_char>)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Vec<libc::c_char>))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<libc::c_char>>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const Vec<libc::c_char>)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type IndirectionResult = LvalueRef<(Key, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Key, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Key, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    type IndirectionResult = LvalueRef<(Key, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Key, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Key, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type IndirectionResult = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Vec<libc::c_char>, i32)>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (Vec<libc::c_char>, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for KeyHash {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_Key_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Key__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_Key__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Cpp17Allocator for Counting_std_pair_const_int__std_basic_string_char___ {
    type ValueType = (i32, Vec<libc::c_char>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (i32, Vec<libc::c_char>) {
        let a = a.as_ptr() as *mut Self;
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (i32, Vec<libc::c_char>), n: usize) {
        let a = a.as_ptr() as *mut Self;
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17Allocator for Own_std_pair_const_Key__int__ {
    type ValueType = (Key, i32);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (Key, i32) {
        let a = a.as_ptr() as *mut Self;
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (Key, i32), n: usize) {
        let a = a.as_ptr() as *mut Self;
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17Allocator for Counting_std_basic_string_char__ {
    type ValueType = Vec<libc::c_char>;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut Vec<libc::c_char> {
        let a = a.as_ptr() as *mut Self;
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut Vec<libc::c_char>, n: usize) {
        let a = a.as_ptr() as *mut Self;
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Cpp17Allocator for Counting_std_pair_const_std_basic_string_char___int__ {
    type ValueType = (Vec<libc::c_char>, i32);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (Vec<libc::c_char>, i32) {
        let a = a.as_ptr() as *mut Self;
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (Vec<libc::c_char>, i32), n: usize) {
        let a = a.as_ptr() as *mut Self;
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Counting_std_pair_const_int__std_basic_string_char___
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Own_std_pair_const_Key__int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counting_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Counting_std_pair_const_std_basic_string_char___int__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counting_std_pair_const_int__std_basic_string_char___ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Own_std_pair_const_Key__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counting_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counting_std_pair_const_std_basic_string_char___int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_forward_list_int__Counting_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__Counting_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_int__Counting_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__Counting_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___Counting_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___Counting_std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___Counting_std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_int_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char__refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_basic_string_char__refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char__refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_basic_string_char__refref_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const piecewise_construct_0);
    std::cell::LazyCell::force(&*&raw const made_124);
    std::cell::LazyCell::force(&*&raw const gone_125);
    std::cell::LazyCell::force(&*&raw const point_130);
}
