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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: u8,
}
pub static mut piecewise_construct_0: libcc2rs::LazyStatic<std_piecewise_construct_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_piecewise_construct_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, P) ; type Pointer = *mut (Vec<libc::c_char>, P) ; type Reference = LvalueRef<(Vec<libc::c_char>, P) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, P) ; type Pointer = *const (Vec<libc::c_char>, P) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, P) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: u8,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) == (*b));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_refref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref_> for std___cpp2rust_tuple_elements_1_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_refref_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int_refref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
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
impl std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: *const [libc::c_char; 2],
    ) {
        let first = (first.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            rest,
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
    pub __base: std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
    ) -> *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 2],
    ) {
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *const [libc::c_char; 2],
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_)
    }
}
impl std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_ {}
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
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 2],
    ) {
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: *const [libc::c_char; 2],
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_>
    for std___cpp2rust_tuple_elements_1_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_)
    }
}
impl std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_ {}
impl std___cpp2rust_tuple_elements_0__int__char_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_1__char_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_0__int__char_ {
    pub __base: std___cpp2rust_tuple_elements_1__char_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__char_>
    for std___cpp2rust_tuple_elements_0__int__char_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__char_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__char_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__char_>
    for std___cpp2rust_tuple_elements_1__char_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__char_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__char_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int__char_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__char_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__char_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__char_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__char_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__char_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__char_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__char_ {}
impl std___cpp2rust_tuple_elements_1__char_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__char_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: libc::c_char,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__char_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__char_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__char_, __base)
            as *mut std___cpp2rust_tuple_elements_1__char_)
    }
}
impl std___cpp2rust_tuple_elements_1__char_ {}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_> for std___cpp2rust_tuple_elements_1_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_>,
) -> *const [libc::c_char; 2] {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__const_char__ref_arr2arr_);
    return (*elements).element;
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_>,
) -> *const [libc::c_char; 2] {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_);
    return (*elements).element;
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__char_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__char_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_>,
) -> LvalueRef<libc::c_char> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = (values.as_ptr() as *mut i32);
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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_refref_);
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int_refref__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: *const [libc::c_char; 2],
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            values_1,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref__const_char__ref_arr2arr_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_,
}
impl std_tuple_int_refref__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
        std___cpp2rust_tuple_elements_0__int_refref__const_char__ref_arr2arr_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_const_char__ref_arr2arr_ {
    pub unsafe fn constructor_2_1(this: *mut Self, values: *const [libc::c_char; 2]) {
        std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_const_char__ref_arr2arr_ {
    pub __elements: std___cpp2rust_tuple_elements_0__const_char__ref_arr2arr_,
}
impl std_tuple_int__char_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<libc::c_char>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_0__int__char_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__char_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__char_,
}
impl std_tuple_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = (values.as_ptr() as *mut i32);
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
pub unsafe fn get_8(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_9(
    t: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
    return LvalueRef::bind(
        ((__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_10(
    t: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
) -> *const [libc::c_char; 2] {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
    return __cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements.__base));
}
pub unsafe fn get_11(t: LvalueRef<std_tuple_const_char__ref_arr2arr_>) -> *const [libc::c_char; 2] {
    let t = (t.as_ptr() as *mut std_tuple_const_char__ref_arr2arr_);
    return __cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements));
}
pub unsafe fn get_12(t: LvalueRef<std_tuple_int__char_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__char_);
    return LvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_13(t: LvalueRef<std_tuple_int__char_>) -> LvalueRef<libc::c_char> {
    let t = (t.as_ptr() as *mut std_tuple_int__char_);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut libc::c_char),
    );
}
pub unsafe fn get_14(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn make_tuple_15(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<libc::c_char>,
) -> std_tuple_int__char_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut libc::c_char);
    return {
        let mut __v: std_tuple_int__char_ = ZeroInitialization::zero_init();
        std_tuple_int__char_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn make_tuple_16(values: RvalueRef<i32>) -> std_tuple_int_ {
    let values = (values.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_ = ZeroInitialization::zero_init();
        std_tuple_int_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub unsafe fn forward_as_tuple_17(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = (values.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub unsafe fn forward_as_tuple_18(
    values_0: RvalueRef<i32>,
    values_1: *const [libc::c_char; 2],
) -> std_tuple_int_refref__const_char__ref_arr2arr_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_refref__const_char__ref_arr2arr_ =
            ZeroInitialization::zero_init();
        std_tuple_int_refref__const_char__ref_arr2arr_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            values_1,
        );
        __v
    };
}
pub unsafe fn forward_as_tuple_19(
    values: *const [libc::c_char; 2],
) -> std_tuple_const_char__ref_arr2arr_ {
    return {
        let mut __v: std_tuple_const_char__ref_arr2arr_ = ZeroInitialization::zero_init();
        std_tuple_const_char__ref_arr2arr_::constructor_2_1(&raw mut __v, values);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, P)>>>,
    args_1: LvalueRef<Const<std_piecewise_construct_t>>,
    args_2: RvalueRef<std_tuple_const_char__ref_arr2arr_>,
    args_3: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, P)>);
    let args_1 = (args_1.as_ptr() as *const std_piecewise_construct_t);
    let args_2 = (args_2.as_ptr() as *mut std_tuple_const_char__ref_arr2arr_);
    let args_3 = (args_3.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__::constructor_1_1(
                __p,
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_21(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, P)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
    args_3: RvalueRef<i32>,
    args_4: *const [libc::c_char; 3],
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, P)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__::constructor_2_2(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
                args_4,
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_22(
    allocator: LvalueRef<Const<CxxAllocator<(i32, P)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
    args_4: *const [libc::c_char; 2],
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__P__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, P)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__P__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__P__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__P__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
                args_4,
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, P)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, P)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<(i32, P)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__P__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, P)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_25(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, P)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, P)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, P)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<(i32, P)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, P)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, P)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___P_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___P_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, P)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, P));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__P_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__P_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, P)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, P));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, P)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, P)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, P)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  = ( * this ) . __node_ ; __cpp2rust_delete_23 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__P__,
    pub __allocator_: *mut CxxAllocator<(i32, P)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, P)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, P)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__P__  = ( * this ) . __node_ ; __cpp2rust_delete_24 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P____std_pair_const_std_basic_string_char___P___std_allocator_std_pair_const_std_basic_string_char___P___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__P___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__P____std_pair_const_int__P___std_allocator_std_pair_const_int__P___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args_0: LvalueRef<Const<std_piecewise_construct_t>>,
        args_1: RvalueRef<std_tuple_const_char__ref_arr2arr_>,
        args_2: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    ) {
        let args_0 = (args_0.as_ptr() as *const std_piecewise_construct_t);
        let args_1 = (args_1.as_ptr() as *mut std_tuple_const_char__ref_arr2arr_);
        let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        pair_construct_27(&raw mut (*this).value, (*args_0), (*args_1), {
            let mut __v: std_tuple_int_refref__const_char__ref_arr2arr_ =
                ZeroInitialization::zero_init();
            std_tuple_int_refref__const_char__ref_arr2arr_::constructor_5(
                &raw mut __v,
                RvalueRef::bind(args_2),
            );
            __v
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
        args_2: RvalueRef<i32>,
        args_3: *const [libc::c_char; 3],
    ) {
        let key = (key.as_ptr() as *mut Vec<libc::c_char>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (&raw mut (*&raw mut (*this).value).0)
                    .write(std::mem::replace((&mut (*key)), vec![0]));
                P::constructor_1(
                    &raw mut (*&raw mut (*this).value).1,
                    (*args_2),
                    ParameterObject::bind(temporary!(
                        __tmp_0 = {
                            let mut __tmp_1 = { (*args_3).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_1),
                                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                );
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, P),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__)
    }
}
pub unsafe fn __cpp2rust_tree_next_28(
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
pub unsafe fn __cpp2rust_tree_previous_29(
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
pub unsafe fn __cpp2rust_tree_replace_30(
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
pub unsafe fn __cpp2rust_tree_rotate_left_31(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_30(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_32(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_30(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_33(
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
                __cpp2rust_tree_rotate_left_31(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_32(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_32(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_31(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, P)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>
    {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_);
        (*this).__link_ = __cpp2rust_tree_next_28((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_);
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_28((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, P);
    type Pointer = *mut (Vec<libc::c_char>, P);
    type Reference = LvalueRef<(Vec<libc::c_char>, P)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, P);
    type Pointer = *const (Vec<libc::c_char>, P);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, P)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_34(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, P)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); __cpp2rust_delete_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_29 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_33 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___P_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ ) , ) ;
link = left ;
} } pub unsafe fn emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_, bool) , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_const_char__ref_arr2arr_ >, args_2: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let args_0 = (args_0.as_ptr() as *const std_piecewise_construct_t ); let args_1 = (args_1.as_ptr() as *mut std_tuple_const_char__ref_arr2arr_ ); let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_ ); ( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__insert_node ( LvalueRef::bind(this ) , __return , _node , ) } ) ;
return ;
;
} unsafe fn __new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_const_char__ref_arr2arr_ >, args_2: RvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let args_0 = (args_0.as_ptr() as *const std_piecewise_construct_t ); let args_1 = (args_1.as_ptr() as *mut std_tuple_const_char__ref_arr2arr_ ); let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_ ); return __cpp2rust_new_node_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_const_char__ref_arr3arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, args_2: RvalueRef<i32 >, args_3 : *const [ libc::c_char ; 3] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char> ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , args_3 , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___P__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___P__value_compare {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_> for std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ) } }
impl Downcast<std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ ) -> *mut std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___  { (derived_ptr!(__p, std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___, __base) as *mut std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ ) } }
impl std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9_int_const_char__ref_arr3arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 3] , ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let args_1 = (args_1.as_ptr() as *mut i32 ); std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::__try_emplace_12_class_std_basic_string_char__int_const_char__ref_arr3arr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char__int_const_char__ref_arr3arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 3] , ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let args_1 = (args_1.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_3: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___P__  = ( { temporary!(__tmp_3 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_const_char__ref_arr3arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_3 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , args_2 , ) } ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: u8,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = (this.as_ptr() as *const std_hash_int_);
        return (value as usize);
    }
}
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
impl std___cpp2rust_hash_node_std_pair_const_int__P__ {}
impl std___cpp2rust_hash_node_std_pair_const_int__P__ {}
impl std___cpp2rust_hash_node_std_pair_const_int__P__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
        args_3: *const [libc::c_char; 2],
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (&raw mut (*&raw mut (*this).value).0).write((*key));
                P::constructor_1(
                    &raw mut (*&raw mut (*this).value).1,
                    (*args_2),
                    ParameterObject::bind(temporary!(
                        __tmp_4 = {
                            let mut __tmp_5 = { (*args_3).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_5),
                                (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                );
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__P__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, P),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__P__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_pair_const_int__P__,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__P__> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__P__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_hash_node_std_pair_const_int__P__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__P__)
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_35(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_36))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_37))[((first).wrapping_add(half))]
            as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*libcc2rs::LazyStatic::get(&raw mut primes_37))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, P)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__P___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__P__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__P__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__P___false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__P___false_);
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, P);
    type Pointer = *mut (i32, P);
    type Reference = LvalueRef<(i32, P)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__P___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__P___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__P___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, P);
    type Pointer = *const (i32, P);
    type Reference = LvalueRef<Const<(i32, P)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__P___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__P___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__P___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, P)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, P)> >>, ) { let hash = (hash.as_ptr() as *const std_hash_int_ ); let equal = (equal.as_ptr() as *const std_equal_to_int_ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, P)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); __cpp2rust_delete_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__P_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__P__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__P__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__P__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__P__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_35 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__P___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * ((std___cpp2rust_key_of_map_int__P_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ = std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__find_82_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__P_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__P__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__P__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __new_69_struct_std___cpp2rust_mapped_int_int_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, args_3 : *const [ libc::c_char ; 2] , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__P__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , args_3 , ) } ) ;
} unsafe fn __find_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__P__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__P__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__P__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
static mut small_36: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_37: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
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
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_> for std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ { unsafe fn upcast(__p: *mut std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ ) -> *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ) } }
impl Downcast<std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___> for std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ ) -> *mut std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___  { (derived_ptr!(__p, std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___, __base) as *mut std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ ) } }
impl std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_6: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_7: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_8: CxxAllocator<(i32, P)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_6 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_7 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_8 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<P > { let this = (this.as_ptr() as *mut std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ ); let key = (key.as_ptr() as *const i32 ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ = ( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__find_82_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( _key ) , _code , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ ); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8_int_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__P___false_, bool) , key: RvalueRef<i32 >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___ ); let key = (key.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut i32 ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__P__ = std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__find_82_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__P___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__P___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_9: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__P__  = ( { temporary!(__tmp_9 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__new_69_struct_std___cpp2rust_mapped_int_int_const_char__ref_arr2arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_9 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , args_2 , ) } ) ; std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , _node , code , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct P {
    pub a: i32,
    pub b: Vec<libc::c_char>,
}
impl P {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut a: i32,
        b: ParameterObject<Vec<libc::c_char>>,
    ) {
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).b).write((*b).clone());
    }
}
impl Destructible for P {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut P);
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, ((*this).a));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, ((i32, P)), |p| {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        pair_construct_39(
            p,
            (*libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0)),
            ({
                temporary!(__tmp_10 = 1);
                forward_as_tuple_17(RvalueRef::bind(&mut __tmp_10))
            }),
            ({
                temporary!(__tmp_11 = 2);
                forward_as_tuple_18(
                    RvalueRef::bind(&mut __tmp_11),
                    &std::mem::transmute(*b"x\0"),
                )
            }),
        )
    });
    libc::printf(
        c"%d %d %s\n".as_ptr() as *const libc::c_char,
        ((p).0),
        ((p).1.a),
        (((p).1.b).as_ptr()),
    );
    object!(m, std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::constructor_1());
    {
        temporary!(__tmp_12: std_tuple_const_char__ref_arr2arr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std_tuple_int_refref__const_char__ref_arr2arr_ = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_12 = forward_as_tuple_19(&std::mem::transmute(*b"k\0"),));
                temporary!(
                    __tmp_13 = ({
                        temporary!(__tmp_14 = 3);
                        forward_as_tuple_18(
                            RvalueRef::bind(&mut __tmp_14),
                            &std::mem::transmute(*b"y\0"),
                        )
                    })
                );
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_const_char__ref_arr2arr__class_std_tuple_int_refref__const_char__ref_arr2arr_ ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0)) ) , RvalueRef ::bind ( & mut __tmp_12 ) , RvalueRef ::bind ( & mut __tmp_13 ) , )
            });
        }
    };
    {
        temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_15 = std::slice::from_raw_parts(
                        (c"z".as_ptr()),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                temporary!(__tmp_16 = 4);
                std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::try_emplace_9_int_const_char__ref_arr3arr ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_15 ) , RvalueRef ::bind ( & mut __tmp_16 ) , & std::mem::transmute(*b"zz\0") , )
            });
        }
    };
    {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_17 = std::slice::from_raw_parts(
                        (c"z".as_ptr()),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                temporary!(__tmp_18 = 5);
                std_map_std_basic_string_char___P__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P___::try_emplace_9_int_const_char__ref_arr3arr ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_17 ) , RvalueRef ::bind ( & mut __tmp_18 ) , & std::mem::transmute(*b"zz\0") , )
            });
        }
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_  = & __begin1 ;
            operator_ne_34(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_40 : *mut (Vec<libc::c_char>, P) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, P) ) ) ;
                let k: *const Vec<libc::c_char> = &mut *(*__decomp_40).get_mut::<0>();
                let v: *mut P = &mut *(*__decomp_40).get_mut::<1>();
                libc::printf(
                    c"%s %d ".as_ptr() as *const libc::c_char,
                    ((*k).as_ptr()),
                    ((*v).a),
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(q, ((Vec<libc::c_char>, i32)), |q| {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        pair_construct_41(
            q,
            (*libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0)),
            ({
                temporary!(__tmp_19 = 3);
                temporary!(__tmp_20 = ('c' as libc::c_char));
                make_tuple_15(
                    RvalueRef::bind(&mut __tmp_19),
                    RvalueRef::bind(&mut __tmp_20),
                )
            }),
            ({
                temporary!(__tmp_21 = 9);
                make_tuple_16(RvalueRef::bind(&mut __tmp_21))
            }),
        )
    });
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (((q).0).as_ptr()),
        ((q).1),
    );
    object!(u, std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___::constructor_1());
    {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_hash_iterator_std_pair_const_int__P___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_22 = 1);
                temporary!(__tmp_23 = 7);
                std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___::try_emplace_8_int_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut u ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_22 ) , RvalueRef ::bind ( & mut __tmp_23 ) , & std::mem::transmute(*b"a\0") , )
            });
        }
    };
    {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( ( * ((( { temporary!(__tmp_24 = 1 ); std_unordered_map_int__P__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P___::at_4 ( LvalueRef::bind(&raw mut u ) , LvalueRef ::bind ( & mut __tmp_24 ) , ) } ) ).as_ptr() as *mut P ) ) . a ) , )
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0__1_ {
    __empty: u8,
}
pub unsafe fn pair_piecewise_42(
    __return: *mut (Vec<libc::c_char>, P),
    first: LvalueRef<std_tuple_const_char__ref_arr2arr_>,
    second: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = (first.as_ptr() as *mut std_tuple_const_char__ref_arr2arr_);
    let second = (second.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
    {
        temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (&raw mut (*__return).0).write({
                let mut __tmp_25 = { (*get_11(LvalueRef::bind(first))).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_25),
                    (0..).take_while(|&i| *(__tmp_25).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            P::constructor_1(
                &raw mut (*__return).1,
                (*((get_9(LvalueRef::bind(second))).as_ptr() as *mut i32)),
                ParameterObject::bind(temporary!(
                    __tmp_26 = {
                        let mut __tmp_27 = { (*get_10(LvalueRef::bind(second))).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_27),
                            (0..).take_while(|&i| *(__tmp_27).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
            );
        }
    };
    return;
}
pub unsafe fn pair_piecewise_43(
    __return: *mut (i32, P),
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_int_refref__const_char__ref_arr2arr_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = (first.as_ptr() as *mut std_tuple_int_refref_);
    let second = (second.as_ptr() as *mut std_tuple_int_refref__const_char__ref_arr2arr_);
    {
        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (&raw mut (*__return).0)
                .write((*((get_8(LvalueRef::bind(first))).as_ptr() as *mut i32)));
            P::constructor_1(
                &raw mut (*__return).1,
                (*((get_9(LvalueRef::bind(second))).as_ptr() as *mut i32)),
                ParameterObject::bind(temporary!(
                    __tmp_28 = {
                        let mut __tmp_29 = { (*get_10(LvalueRef::bind(second))).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_29),
                            (0..).take_while(|&i| *(__tmp_29).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
            );
        }
    };
    return;
}
pub unsafe fn pair_piecewise_44(
    __return: *mut (Vec<libc::c_char>, i32),
    first: LvalueRef<std_tuple_int__char_>,
    second: LvalueRef<std_tuple_int_>,
    mut _a2: cpp2rust_library_pair_indexes_0__1_,
    mut _a3: cpp2rust_library_pair_indexes_0_,
) {
    let first = (first.as_ptr() as *mut std_tuple_int__char_);
    let second = (second.as_ptr() as *mut std_tuple_int_);
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_30 =
                { ((*((get_12(LvalueRef::bind(first))).as_ptr() as *mut i32)) as usize) };
            vec![
                (*((get_13(LvalueRef::bind(first),)).as_ptr() as *mut libc::c_char));
                (__tmp_30) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
        (&raw mut (*__return).1).write((*((get_14(LvalueRef::bind(second))).as_ptr() as *mut i32)));
    };
    return;
}
pub unsafe fn pair_construct_27(
    __return: *mut (Vec<libc::c_char>, P),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_const_char__ref_arr2arr_,
    mut second: std_tuple_int_refref__const_char__ref_arr2arr_,
) {
    pair_piecewise_42(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes_0__1_>::default(),
    );
    return;
}
pub unsafe fn pair_construct_39(
    __return: *mut (i32, P),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref_,
    mut second: std_tuple_int_refref__const_char__ref_arr2arr_,
) {
    pair_piecewise_43(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes_0__1_>::default(),
    );
    return;
}
pub unsafe fn pair_construct_41(
    __return: *mut (Vec<libc::c_char>, i32),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int__char_,
    mut second: std_tuple_int_,
) {
    pair_piecewise_44(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0__1_>::default(),
        <cpp2rust_library_pair_indexes_0_>::default(),
    );
    return;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, P)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, P)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, P))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    type IndirectionResult = LvalueRef<(i32, P)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, P)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, P))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___P___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__P___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_int__std_pair_const_int__P___std___cpp2rust_key_of_map_int__P___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__P____true_::copy_assign is never defined") } }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___P___std___cpp2rust_key_of_map_std_basic_string_char___P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___P____true_::copy_assign is never defined") } }
impl CopyAssignable for std_tuple_const_char__ref_arr2arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char__ref_arr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_char__ref_arr2arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char__ref_arr2arr_::move_assign is never defined")
    }
}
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
impl CopyAssignable for std_tuple_int__char_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__char_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__char_::move_assign is never defined")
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
impl CopyAssignable for std_tuple_int_refref__const_char__ref_arr2arr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__const_char__ref_arr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__const_char__ref_arr2arr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__const_char__ref_arr2arr_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0);
}
