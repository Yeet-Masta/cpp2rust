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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, *mut i32) ; type Pointer = *mut (Vec<libc::c_char>, *mut i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, *mut i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, *mut i32) ; type Pointer = *const (Vec<libc::c_char>, *mut i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, *mut i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: EmptyObject,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_;
        return value as usize;
    }
}
pub unsafe fn __invoke_0(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return LvalueRef::bind(
            &mut (*(((*f).call(LvalueRef::bind(args_1), *args_2)).as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: EmptyObject,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) == (*b);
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
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
        rest: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let first = first.as_ptr() as *const i32;
        let rest = rest.as_ptr() as *const Vec<libc::c_char>;
        std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_,
    pub element: *const i32,
}
impl std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_ {}
impl std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let first = first.as_ptr() as *const Vec<libc::c_char>;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(first);
    }
}
impl std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut Vec<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut *mut Vec<libc::c_char>;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write((*first).cast_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *const Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_ {}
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
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Vec<libc::c_char>>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut Vec<libc::c_char>;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    pub element: *mut Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<*mut Vec<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut *mut Vec<libc::c_char>;
        std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_::constructor_2_2(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_ {}
impl std___cpp2rust_tuple_elements_0__const_char_ptr__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 4],
        rest: RvalueRef<i32>,
    ) {
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first).as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__const_char_ptr__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: *const libc::c_char,
}
impl std___cpp2rust_tuple_elements_0__const_char_ptr__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_2 = rest_2.as_ptr() as *mut i32;
        let rest_3 = rest_3.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref__int_ref_,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_2__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2__int_ref_,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_1__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_2__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__int_ref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_2__int_ref_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_3_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_2 = rest_2.as_ptr() as *mut i32;
        let rest_3 = rest_3.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_1__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_2__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int__int_ {}
impl std___cpp2rust_tuple_elements_2__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_2__int_ {}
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
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2_ {
    __empty: EmptyObject,
}
pub static mut value_1: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_int__const_std_basic_string_char__ref__ {
    __empty: EmptyObject,
}
pub static mut value_2: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_const_int_ref__const_std_basic_string_char__ref__ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr__int_>,
) -> LvalueRef<*const libc::c_char> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_char_ptr__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_13(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_>,
    >,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_14(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements = elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_1__const_std_basic_string_char__ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_15(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_>,
    >,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_;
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
impl std_tuple_const_int_ref__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<Const<i32>>,
        values_1: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let values_0 = values_0.as_ptr() as *const i32;
        let values_1 = values_1.as_ptr() as *const Vec<libc::c_char>;
        std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_const_int_ref__const_std_basic_string_char__ref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple_const_int_ref__const_std_basic_string_char__ref_ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__const_int_ref__const_std_basic_string_char__ref_,
}
impl std_tuple_std_basic_string_char__ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<Vec<libc::c_char>>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut Vec<libc::c_char>;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_basic_string_char__ref__int_ref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_basic_string_char__ref__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_basic_string_char__ref__int_ref_,
}
impl std_tuple_std_basic_string_char__ref__int_ref_ {
    pub unsafe fn operator_assign_22_const_char_ptr_int_0(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_const_char_ptr__int_>,
    ) -> LvalueRef<std_tuple_std_basic_string_char__ref__int_ref_> {
        let this = this.as_ptr() as *mut std_tuple_std_basic_string_char__ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_const_char_ptr__int_;
        std_tuple_std_basic_string_char__ref__int_ref_::__assign_moved_30_const_char_ptr_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_30_const_char_ptr_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_const_char_ptr__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_basic_string_char__ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_const_char_ptr__int_;
        {
            match (
                {
                    *((__cpp2rust_element_6(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                        as *mut *const libc::c_char)
                },
                ((__cpp2rust_element_5(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
            ) {
                (mut __tmp_0, __tmp_1) => {
                    let mut __s =
                        ::std::slice::from_raw_parts(__tmp_0, libc::strlen(__tmp_0)).to_vec();
                    __s.push(0);
                    (*__tmp_1) = __s;
                }
            };
            (*((__cpp2rust_element_3(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_4(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
        };
    }
}
impl std_tuple_int__const_std_basic_string_char__ref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<*mut Vec<libc::c_char>>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut *mut Vec<libc::c_char>;
        std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_::constructor_2_1(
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
pub struct std_tuple_int__const_std_basic_string_char__ref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple_int__const_std_basic_string_char__ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__const_std_basic_string_char__ref_,
}
impl std_tuple_const_char_ptr__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: *const [libc::c_char; 4],
        values_1: RvalueRef<i32>,
    ) {
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__const_char_ptr__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            values_0,
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_const_char_ptr__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_const_char_ptr__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__const_char_ptr__int_,
}
impl std_tuple_int_ref__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        let values_2 = values_2.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            LvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int_ref__int_ref__int_ref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__int_ref__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref__int_ref_ {
    pub unsafe fn operator_assign_22_int_int_int_0(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int__int_>,
    ) -> LvalueRef<std_tuple_int_ref__int_ref__int_ref_> {
        let this = this.as_ptr() as *mut std_tuple_int_ref__int_ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_int__int__int_;
        std_tuple_int_ref__int_ref__int_ref_::__assign_moved_30_int_int_int_0_1_2(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1__2_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_30_int_int_int_0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int__int_>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_int_ref__int_ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_int__int__int_;
        {
            (*((__cpp2rust_element_11(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = *((__cpp2rust_element_12(LvalueRef::bind(&mut (*other).__elements)))
                .as_ptr() as *mut i32);
            {
                (*((__cpp2rust_element_9(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_element_10(LvalueRef::bind(&mut (*other).__elements.__base)))
                        .as_ptr() as *mut i32);
                (*((__cpp2rust_element_7(LvalueRef::bind(&mut (*this).__elements.__base.__base)))
                    .as_ptr() as *mut i32)) = *((__cpp2rust_element_8(LvalueRef::bind(
                    &mut (*other).__elements.__base.__base,
                )))
                .as_ptr() as *mut i32)
            }
        };
    }
}
impl std_tuple_int__int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        let values_2 = values_2.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            LvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__int_,
}
pub unsafe fn get_16(
    t: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    return LvalueRef::bind(
        (__cpp2rust_element_13(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_17(
    t: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t = t.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    return LvalueRef::bind(
        (__cpp2rust_element_14(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_18(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = t.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    return LvalueRef::bind(
        (__cpp2rust_element_15(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32,
    );
}
pub unsafe fn get_19(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t = t.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    return LvalueRef::bind(
        (__cpp2rust_element_14(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn make_tuple_20(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<*mut Vec<libc::c_char>>,
) -> std_tuple_int__const_std_basic_string_char__ref_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut *mut Vec<libc::c_char>;
    return {
        let mut __v: std_tuple_int__const_std_basic_string_char__ref_ =
            ZeroInitialization::zero_init();
        std_tuple_int__const_std_basic_string_char__ref_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn make_tuple_21(
    values_0: *const [libc::c_char; 4],
    values_1: RvalueRef<i32>,
) -> std_tuple_const_char_ptr__int_ {
    let values_1 = values_1.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_const_char_ptr__int_ = ZeroInitialization::zero_init();
        std_tuple_const_char_ptr__int_::constructor_3_1(
            &raw mut __v,
            values_0,
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn make_tuple_22(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
    values_2: LvalueRef<i32>,
) -> std_tuple_int__int__int_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut i32;
    let values_2 = values_2.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int__int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int__int_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            LvalueRef::bind(values_2),
        );
        __v
    };
}
pub unsafe fn tie_23(
    values_0: LvalueRef<Const<i32>>,
    values_1: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_tuple_const_int_ref__const_std_basic_string_char__ref_ {
    let values_0 = values_0.as_ptr() as *const i32;
    let values_1 = values_1.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_tuple_const_int_ref__const_std_basic_string_char__ref_ =
            ZeroInitialization::zero_init();
        std_tuple_const_int_ref__const_std_basic_string_char__ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn tie_24(
    values_0: LvalueRef<Vec<libc::c_char>>,
    values_1: LvalueRef<i32>,
) -> std_tuple_std_basic_string_char__ref__int_ref_ {
    let values_0 = values_0.as_ptr() as *mut Vec<libc::c_char>;
    let values_1 = values_1.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_std_basic_string_char__ref__int_ref_ =
            ZeroInitialization::zero_init();
        std_tuple_std_basic_string_char__ref__int_ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn tie_25(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
    values_2: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref__int_ref_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_1 = values_1.as_ptr() as *mut i32;
    let values_2 = values_2.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int_ref__int_ref__int_ref_ = ZeroInitialization::zero_init();
        std_tuple_int_ref__int_ref__int_ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            LvalueRef::bind(values_2),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_apply_26(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>>,
    t: RvalueRef<(LvalueRef<i32>, i32)>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>;
    let t = t.as_ptr() as *mut (LvalueRef<i32>, i32);
    return LvalueRef::bind(
        ({
            let _args_1: *mut i32 = (*(&mut *(*t).get_mut::<0>())).as_ptr() as *mut i32;
            let _args_2: *mut i32 = &mut *(*t).get_mut::<1>();
            __invoke_0(
                LvalueRef::bind(f),
                LvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        })
        .as_ptr() as *mut i32,
    );
}
pub unsafe fn apply_27(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>>,
    t: RvalueRef<(LvalueRef<i32>, i32)>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>;
    let t = t.as_ptr() as *mut (LvalueRef<i32>, i32);
    return LvalueRef::bind(
        (__cpp2rust_apply_26(
            LvalueRef::bind(f),
            RvalueRef::bind(t),
            <std___cpp2rust_indices_0__1_>::default(),
        ))
        .as_ptr() as *mut i32,
    );
}
pub unsafe fn __cpp2rust_tuple_less_28(
    a: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    {
        return ((*((get_16(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_16(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_16(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_16(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_29(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_29(
    a: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    {
        return ((*((get_17(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
            .compare_chars(
                (*((get_17(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
            )
            .is_lt())
            || ((!((*((get_17(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((get_17(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)).chars(),
                )
                .is_lt()))
                && (__cpp2rust_tuple_less_30(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_30(
    a: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_31(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    {
        return ((*((get_18(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_18(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_18(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_18(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_32(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_32(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    {
        return ((*((get_19(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>))
            .compare_chars(
                (*((get_19(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>)).chars(),
            )
            .is_lt())
            || ((!((*((get_19(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((get_19(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)).chars(),
                )
                .is_lt()))
                && (__cpp2rust_tuple_less_33(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_33(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_lt_34(
    a: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_int__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_int__const_std_basic_string_char__ref_;
    return __cpp2rust_tuple_less_28(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_lt_35(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_std_basic_string_char__ref_>>,
) -> bool {
    let a = a.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    let b = b.as_ptr() as *const std_tuple_const_int_ref__const_std_basic_string_char__ref_;
    return __cpp2rust_tuple_less_31(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_36(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Vec<libc::c_char>>,
    args_3: RvalueRef<*mut i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___
{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let args_3 = args_3.as_ptr() as *mut *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___::constructor_2_1(__p,   * args_1   , LvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_37(
    allocator: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___::constructor_2_1(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_38(
    allocator: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
    args: LvalueRef<(i32, (*mut Rec, i32))>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    let args = args.as_ptr() as *mut (i32, (*mut Rec, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_39(
    allocator: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
    args: RvalueRef<(i32, (*mut Rec, i32))>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    let args = args.as_ptr() as *mut (i32, (*mut Rec, i32));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_40(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, *mut i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___
{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_41(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, *mut i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___
{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_42(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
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
pub unsafe fn __cpp2rust_delete_43(
    allocator: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_44(
    __return: *mut CxxAllocator<(i32, (*mut Rec, i32))>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_45(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_46(
    a: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_47(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_48(
    a: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_49(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_50(
    allocator: LvalueRef<CxxAllocator<(i32, (*mut Rec, i32))>>,
    other: LvalueRef<CxxAllocator<(i32, (*mut Rec, i32))>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, (*mut Rec, i32))>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, (*mut Rec, i32))>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_51(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_52(
    allocator: LvalueRef<CxxAllocator<(i32, (*mut Rec, i32))>>,
    other: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, (*mut Rec, i32))>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, *mut i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, *mut i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, *mut i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, (*mut Rec, i32))>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, (*mut Rec, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  = ( * this ) . __node_ ; __cpp2rust_delete_42 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___,
    pub __allocator_: *mut CxxAllocator<(i32, (*mut Rec, i32))>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, (*mut Rec, i32))> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, (*mut Rec, i32))>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___  = ( * this ) . __node_ ; __cpp2rust_delete_43 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____std_pair_const_std_basic_string_char___std_reference_wrapper_int____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int_____std_pair_const_int__std_pair_Rec_ptr__int____std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, (*mut Rec, i32))>) {
        let args = args.as_ptr() as *mut (i32, (*mut Rec, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, (*mut Rec, i32))>) {
        let args = args.as_ptr() as *mut (i32, (*mut Rec, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write((std::ptr::null_mut(), 0_i32));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, (*mut Rec, i32)),
}
pub unsafe fn __cpp2rust_next_bucket_count_54(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_55))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_56))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_56))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, (*mut Rec, i32))> {
        let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___,
                __base
            )
                as *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  ;
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ =   * this   ;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    type DifferenceType = isize;
    type ValueType = (i32, (*mut Rec, i32));
    type Pointer = *mut (i32, (*mut Rec, i32));
    type Reference = LvalueRef<(i32, (*mut Rec, i32))>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_
{
    type DifferenceType = isize;
    type ValueType = (i32, (*mut Rec, i32));
    type Pointer = *const (i32, (*mut Rec, i32));
    type Reference = LvalueRef<Const<(i32, (*mut Rec, i32))>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_57(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    type DifferenceType = isize;
    type ValueType = (i32, (*mut Rec, i32));
    type Pointer = *mut (i32, (*mut Rec, i32));
    type Reference = LvalueRef<(i32, (*mut Rec, i32))>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_int__std_pair_Rec_ptr__int____true_
{
    type DifferenceType = isize;
    type ValueType = (i32, (*mut Rec, i32));
    type Pointer = *const (i32, (*mut Rec, i32));
    type Reference = LvalueRef<Const<(i32, (*mut Rec, i32))>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, (*mut Rec, i32))>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, (*mut Rec, i32))> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_int_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, (*mut Rec, i32))>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_44 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; __cpp2rust_delete_43 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; if   { let _a: *const CxxAllocator<(i32, (*mut Rec, i32))>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, (*mut Rec, i32))>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_2: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  = & position ; temporary!(__tmp_2 = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_57 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___  = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__new_77_struct_std_pair_const_int__struct_std_pair_struct_Rec_ptr__int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, (*mut Rec, i32)) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_54 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; { std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__find_91_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__new_77_struct_std_pair_const_int__struct_std_pair_struct_Rec_ptr__int____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_37 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__struct_std_pair_struct_Rec_ptr__int____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, (*mut Rec, i32)) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let args =  args.as_ptr() as *mut (i32, (*mut Rec, i32))  ; return __cpp2rust_new_node_38 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__struct_std_pair_struct_Rec_ptr__int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, (*mut Rec, i32)) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let args =  args.as_ptr() as *mut (i32, (*mut Rec, i32))  ; return __cpp2rust_new_node_39 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, (*mut Rec, i32))>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, (*mut Rec, i32))>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_52 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, (*mut Rec, i32))>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, (*mut Rec, i32))>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, (*mut Rec, i32))>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, (*mut Rec, i32))>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_50 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_55: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_56: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_ , }
impl std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_3: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_4: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_5: CxxAllocator<(i32, (*mut Rec, i32))> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_3 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_4 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_5 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<(*mut Rec, i32) > { let this =  this.as_ptr() as *mut std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; let key =  key.as_ptr() as *mut i32  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) ,   * key   , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__std_pair_Rec_ptr__int___ = std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__find_91_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_6: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_6 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_6 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____  ; std___cpp2rust_hash_table_int__std_pair_const_int__std_pair_Rec_ptr__int____std___cpp2rust_key_of_map_int__std_pair_Rec_ptr__int____std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int_____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, *mut i32)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, *mut i32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Vec<libc::c_char>>,
        args: RvalueRef<*mut i32>,
    ) {
        let key = key.as_ptr() as *mut Vec<libc::c_char>;
        let args = args.as_ptr() as *mut *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key).clone());
            (&raw mut (*&raw mut (*this).value).1).write(*args);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, *mut i32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_tree_next_59(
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
pub unsafe fn __cpp2rust_tree_previous_60(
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
pub unsafe fn __cpp2rust_tree_replace_61(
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
pub unsafe fn __cpp2rust_tree_rotate_left_62(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_61(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_63(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_61(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_64(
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
                __cpp2rust_tree_rotate_left_62(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_63(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_63(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_62(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, *mut i32) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, *mut i32) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ ) ) . value as *mut (Vec<libc::c_char>, *mut i32)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_59 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_59 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, *mut i32) ; type Pointer = *mut (Vec<libc::c_char>, *mut i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, *mut i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, *mut i32) ; type Pointer = *const (Vec<libc::c_char>, *mut i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, *mut i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_65(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_66(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, *mut i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_45 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; __cpp2rust_delete_42 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = & position ; temporary!(__tmp_7 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_66 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) }   } { 'for_body: { { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_reference_wrapper_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, *mut i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_60 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_64 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; { return { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_9, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_9 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_reference_wrapper_int____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__ref_class_std_reference_wrapper_int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Vec<libc::c_char> >, args_2: RvalueRef<*mut i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; let args_2 =  args_2.as_ptr() as *mut *mut i32  ; return __cpp2rust_new_node_36 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_reference_wrapper_int____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, *mut i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, *mut i32)  ; return __cpp2rust_new_node_40 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_reference_wrapper_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, *mut i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, *mut i32)  ; return __cpp2rust_new_node_41 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, *mut i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_51 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_reference_wrapper_int___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_reference_wrapper_int___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_ , }
impl std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<*mut i32 > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_  = & position ; temporary!(__tmp_10 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_65 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }   } { std::process::abort() ;
} return LvalueRef ::bind ( & mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , )   ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn emplace_8_class_std_basic_string_char__ref_class_std_reference_wrapper_int__0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_, bool) , key: LvalueRef<Vec<libc::c_char> >, value: RvalueRef<*mut i32 >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let value =  value.as_ptr() as *mut *mut i32  ; std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::__try_emplace_18_class_std_basic_string_char__ref_class_std_reference_wrapper_int_ ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char__ref_class_std_reference_wrapper_int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_, bool) , key: LvalueRef<Vec<libc::c_char> >, args: RvalueRef<*mut i32 >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let args =  args.as_ptr() as *mut *mut i32  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_reference_wrapper_int___  =   { temporary!(__tmp_11 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__ref_class_std_reference_wrapper_int_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_11 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_reference_wrapper_int____std___cpp2rust_key_of_map_std_basic_string_char___std_reference_wrapper_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Rec {
    pub name: Vec<libc::c_char>,
    pub score: i32,
    pub w: f64,
}
impl Rec {
    pub unsafe fn key(
        this: LvalueRef<Const<Self>>,
    ) -> std_tuple_const_int_ref__const_std_basic_string_char__ref_ {
        let this = this.as_ptr() as *const Rec;
        return {
            let _values_0: *const i32 = &(*this).score;
            let _values_1: *const Vec<libc::c_char> = &(*this).name;
            tie_23(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Rec>) {
        let _a0 = _a0.as_ptr() as *mut Rec;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        (&raw mut (*this).score).write((*_a0).score);
        (&raw mut (*this).w).write((*_a0).w);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).score).write(0_i32);
        (&raw mut (*this).w).write(0_f64);
    }
}
pub unsafe fn view_67(
    __return: *mut (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<i32>),
    r: LvalueRef<Rec>,
) {
    let r = r.as_ptr() as *mut Rec;
    __return.write((
        (&mut (*r).name).bind_lvalue_const(),
        (&mut (*r).score).bind_lvalue(),
    ));
    return;
}
pub unsafe fn edit_68(r: LvalueRef<Rec>) -> std_tuple_std_basic_string_char__ref__int_ref_ {
    let r = r.as_ptr() as *mut Rec;
    return {
        let _values_0: *mut Vec<libc::c_char> = &mut (*r).name;
        let _values_1: *mut i32 = &mut (*r).score;
        tie_24(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<Rec>, |v| {
        temporary!(__tmp_12: [ Rec ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_12 = [
                        Rec {
                            name: std::slice::from_raw_parts(
                                c"ann".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"ann".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec(),
                            score: 3,
                            w: 0.5_f64,
                        },
                        Rec {
                            name: std::slice::from_raw_parts(
                                c"bob".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"bob".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec(),
                            score: 9,
                            w: 1.5_f64,
                        },
                        Rec {
                            name: std::slice::from_raw_parts(
                                c"cy".as_ptr(),
                                (0..).take_while(|&i| *(c"cy".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                            score: 3,
                            w: 2.5_f64,
                        },
                    ]
                ) as *const Rec,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_13: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13 = (v).begin());
            temporary!(__tmp_14 = (v).end());
            sort_69(
                ParameterObject::bind(&mut __tmp_13),
                ParameterObject::bind(&mut __tmp_14),
                FnPtr::<fn(LvalueRef<Const<Rec>>, LvalueRef<Const<Rec>>) -> bool>::new(
                    |a: LvalueRef<Const<Rec>>, b: LvalueRef<Const<Rec>>| -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Rec;
                            let b = b.as_ptr() as *const Rec;
                            return {
                                temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
                                temporary!(__tmp_17: *mut Vec<libc::c_char> = ZeroInitialization::zero_init());
                                temporary!(__tmp_15: std_tuple_int__const_std_basic_string_char__ref_ = ZeroInitialization::zero_init());
                                temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
                                temporary!(__tmp_20: *mut Vec<libc::c_char> = ZeroInitialization::zero_init());
                                temporary!(__tmp_18: std_tuple_int__const_std_basic_string_char__ref_ = ZeroInitialization::zero_init());
                                {
                                    temporary!(
                                        __tmp_15 = {
                                            temporary!(__tmp_16 = -(*a).score);
                                            temporary!(
                                                __tmp_17 = cref_70(LvalueRef::bind(&(*a).name),)
                                            );
                                            make_tuple_20(
                                                RvalueRef::bind(&mut __tmp_16),
                                                RvalueRef::bind(&mut __tmp_17),
                                            )
                                        }
                                    );
                                    temporary!(
                                        __tmp_18 = {
                                            temporary!(__tmp_19 = -(*b).score);
                                            temporary!(
                                                __tmp_20 = cref_70(LvalueRef::bind(&(*b).name),)
                                            );
                                            make_tuple_20(
                                                RvalueRef::bind(&mut __tmp_19),
                                                RvalueRef::bind(&mut __tmp_20),
                                            )
                                        }
                                    );
                                    operator_lt_34(
                                        LvalueRef::bind(&mut __tmp_15),
                                        LvalueRef::bind(&mut __tmp_18),
                                    )
                                }
                            };
                        }
                    },
                ),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<Rec> = (v).begin();
        let mut __end1: RandomAccessIterator<Rec> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let r: *mut Rec =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Rec));
            object!(
                __decomp_71,
                (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<i32>),
                |__decomp_71| view_67(__decomp_71, LvalueRef::bind(r),)
            );
            let n: *const Vec<libc::c_char> =
                (*(&mut *(__decomp_71).get_mut::<0>())).as_ptr() as *const Vec<libc::c_char>;
            let s: *mut i32 = (*(&mut *(__decomp_71).get_mut::<1>())).as_ptr() as *mut i32;
            (*s) = (((*s) as usize).wrapping_add((*n).len() - 1)) as i32;
            libc::printf(
                c"%s:%d ".as_ptr() as *const libc::c_char,
                ((*r).name).as_ptr(),
                (*r).score,
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(by, CxxVector<*mut Rec>, |by| {
        temporary!(__tmp_21: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: CxxAllocator<*mut Rec> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_21 = (v).begin());
            temporary!(__tmp_22 = (v).end());
            temporary!(__tmp_23 = CxxAllocator::zero_init());
            vector_construct_values_72(
                by,
                ParameterObject::bind(&mut __tmp_21),
                ParameterObject::bind(&mut __tmp_22),
                LvalueRef::bind(&mut __tmp_23),
            )
        }
    });
    {
        temporary!(__tmp_24: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_24 = (by).begin());
            temporary!(__tmp_25 = (by).end());
            sort_73(
                ParameterObject::bind(&mut __tmp_24),
                ParameterObject::bind(&mut __tmp_25),
                FnPtr::<fn(LvalueRef<Const<Rec>>, LvalueRef<Const<Rec>>) -> bool>::new(
                    |a: LvalueRef<Const<Rec>>, b: LvalueRef<Const<Rec>>| -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Rec;
                            let b = b.as_ptr() as *const Rec;
                            return {
                                temporary!(__tmp_26: std_tuple_const_int_ref__const_std_basic_string_char__ref_ = ZeroInitialization::zero_init());
                                temporary!(__tmp_27: std_tuple_const_int_ref__const_std_basic_string_char__ref_ = ZeroInitialization::zero_init());
                                {
                                    temporary!(
                                        __tmp_26 = Rec::key(LvalueRef::bind(&raw const (*a)),)
                                    );
                                    temporary!(
                                        __tmp_27 = Rec::key(LvalueRef::bind(&raw const (*b)),)
                                    );
                                    operator_lt_35(
                                        LvalueRef::bind(&mut __tmp_26),
                                        LvalueRef::bind(&mut __tmp_27),
                                    )
                                }
                            };
                        }
                    },
                ),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<*mut Rec> = (by).begin();
        let mut __end1: RandomAccessIterator<*mut Rec> = (by).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let r: *mut Rec = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut Rec);
            (*r).w *= 2_f64;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*r).name).as_ptr());
        }
    }
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)).w,
    );
    {
        temporary!(__tmp_28: std_tuple_std_basic_string_char__ref__int_ref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_29: std_tuple_const_char_ptr__int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_29 = {
                    temporary!(__tmp_30 = 77);
                    make_tuple_21(
                        &std::mem::transmute(*b"dan\0"),
                        RvalueRef::bind(&mut __tmp_30),
                    )
                }
            );
            std_tuple_std_basic_string_char__ref__int_ref_::operator_assign_22_const_char_ptr_int_0(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_28 = edit_68(LvalueRef::bind(&mut (*(v).element(1_usize))),)
                    ))),
                ),
                RvalueRef::bind(&mut __tmp_29),
            )
        }
    };
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        ((*(v).element(1_usize)).name).as_ptr(),
        (*(v).element(1_usize)).score,
    );
    object!(idx, std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::constructor_1());
    {
        let mut __begin1: RandomAccessIterator<Rec> = (v).begin();
        let mut __end1: RandomAccessIterator<Rec> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let r: *mut Rec =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Rec));
            {
                temporary!(__tmp_31: *mut i32 = ZeroInitialization::zero_init());
                {
                    let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_, bool)  = ZeroInitialization::zero_init();
                    {
                        let __object = &raw mut idx;
                        let _key: *mut Vec<libc::c_char> = &mut (*r).name;
                        temporary!(__tmp_31 = ref_74(LvalueRef::bind(&mut (*r).score),));
                        std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::emplace_8_class_std_basic_string_char__ref_class_std_reference_wrapper_int__0 ( LvalueRef::bind(__object) , &raw mut __v , LvalueRef ::bind ( _key ) , RvalueRef ::bind ( & mut __tmp_31 ) , )
                    };
                }
            };
        }
    }
    {
        temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * (  * ((  { temporary!(__tmp_32 = std::slice::from_raw_parts( c"dan" .as_ptr()  , (0..).take_while(|&i| *(c"dan" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_reference_wrapper_int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____::at_6 ( LvalueRef::bind(&raw mut idx ) , LvalueRef ::bind ( & mut __tmp_32 ) , ) }   ).as_ptr() as *mut *mut i32 )   ) ) .postfix_inc()
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(v).element(1_usize)).score,
    );
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let mut c: i32 = 3;
    {
        temporary!(__tmp_33: std_tuple_int_ref__int_ref__int_ref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_34: std_tuple_int__int__int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_34 = make_tuple_22(
                    LvalueRef::bind(&mut c),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                )
            );
            std_tuple_int_ref__int_ref__int_ref_::operator_assign_22_int_int_int_0(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_33 = tie_25(
                            LvalueRef::bind(&mut a),
                            LvalueRef::bind(&mut b),
                            LvalueRef::bind(&mut c),
                        )
                    ))),
                ),
                RvalueRef::bind(&mut __tmp_34),
            )
        }
    };
    libc::printf(c"%d%d%d\n".as_ptr() as *const libc::c_char, a, b, c);
    object!(
        refs,
        CxxVector<(LvalueRef<Vec<libc::c_char>>, i32)>,
        |refs| Constructor::construct(refs, ())
    );
    &mut *CxxVector::emplace_back(
        (&mut refs).bind_lvalue(),
        (
            <LvalueRef<Vec<libc::c_char>>>::bind(&mut (*(v).element(0_usize)).name),
            <RvalueRef<i32>>::bind(&mut (1)),
        ),
    );
    CxxVector::push_back(
        (&mut refs).bind_lvalue(),
        (&mut (((&mut (*(v).element(2_usize)).name).bind_lvalue(), 2))).bind_rvalue(),
    );
    {
        let mut __begin1: RandomAccessIterator<(LvalueRef<Vec<libc::c_char>>, i32)> =
            (refs).begin();
        let mut __end1: RandomAccessIterator<(LvalueRef<Vec<libc::c_char>>, i32)> = (refs).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_75: *mut (LvalueRef<Vec<libc::c_char>>, i32) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (LvalueRef<Vec<libc::c_char>>, i32)));
            let n: *mut Vec<libc::c_char> =
                (*(&mut *(*__decomp_75).get_mut::<0>())).as_ptr() as *mut Vec<libc::c_char>;
            let i: *mut i32 = &mut *(*__decomp_75).get_mut::<1>();
            {
                temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*n).append_chars(
                        (*temporary!(
                            __tmp_35 = i32::format_into(*i, &mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
        }
    }
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        ((*(v).element(0_usize)).name).as_ptr(),
        ((*(v).element(2_usize)).name).as_ptr(),
    );
    object!(um, std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____::constructor_1());
    {
        temporary!(__tmp_37: (*mut Rec, i32) = ZeroInitialization::zero_init());
        temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_37 = (   & mut (*(v ).element( 0_usize  )) as *mut Rec    ,  4  ) ) as *mut (*mut Rec, i32)  ,) { (__tmp_36,) => { MoveAssignable::move_assign(( (  { temporary!(__tmp_38 = 4 ); std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ :: operator_index_4 ( LvalueRef::bind(&raw mut um ) , RvalueRef ::bind ( & mut __tmp_38 ) , ) }   ).as_ptr() as *mut (*mut Rec, i32)   ).bind_lvalue(), (__tmp_36 ).bind_rvalue()).as_ptr() } }
    };
    let __decomp_76: *mut (*mut Rec, i32) = {
        temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
        & mut ( * ((  { temporary!(__tmp_39 = 4 ); std_unordered_map_int__std_pair_Rec_ptr__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__std_pair_Rec_ptr__int____ :: operator_index_4 ( LvalueRef::bind(&raw mut um ) , RvalueRef ::bind ( & mut __tmp_39 ) , ) }   ).as_ptr() as *mut (*mut Rec, i32) ) )
    };
    let ptr: *mut *mut Rec = &mut *(*__decomp_76).get_mut::<0>();
    let k: *mut i32 = &mut *(*__decomp_76).get_mut::<1>();
    (*(*ptr)).score = *k;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)).score,
    );
    let mut add: FnPtr<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>> =
        FnPtr::<fn(LvalueRef<i32>, i32) -> LvalueRef<i32>>::new(
            |x: LvalueRef<i32>, mut y: i32| -> LvalueRef<i32> {
                unsafe {
                    let x = x.as_ptr() as *mut i32;
                    return LvalueRef::bind(match ({ y }, x as *mut i32) {
                        (__tmp_41, __tmp_40) => {
                            __tmp_40.write((*__tmp_40) + __tmp_41);
                            __tmp_40
                        }
                    });
                }
            },
        );
    {
        temporary!(__tmp_42: (LvalueRef<i32 >, i32) = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_42 = ((&mut a).bind_lvalue(), 10));
            apply_27(LvalueRef::bind(&mut add), RvalueRef::bind(&mut __tmp_42))
        })
        .as_ptr() as *mut i32)) *= 2
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, a);
    0
}
pub unsafe fn distance_between_77(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_78(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_43: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_43,
                Constructor::construct(&raw mut __tmp_43, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_44,
                Constructor::construct(&raw mut __tmp_44, ((last).bind_lvalue_const(),))
            );
            distance_between_77(
                ParameterObject::bind(&mut __tmp_43),
                ParameterObject::bind(&mut __tmp_44),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn sort_69(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Rec>>, LvalueRef<Const<Rec>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_45: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_45,
                Constructor::construct(&raw mut __tmp_45, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_46,
                Constructor::construct(&raw mut __tmp_46, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (comp.copy_from())).bind_parameter_object(),
        )
    };
}
pub unsafe fn sort_73(
    first: ParameterObject<RandomAccessIterator<*mut Rec>>,
    last: ParameterObject<RandomAccessIterator<*mut Rec>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Rec>>, LvalueRef<Const<Rec>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*mut Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*mut Rec>;
    {
        temporary!(__tmp_47: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_47,
                Constructor::construct(&raw mut __tmp_47, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_48,
                Constructor::construct(&raw mut __tmp_48, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_79(
                ParameterObject::bind(&mut __tmp_47),
                ParameterObject::bind(&mut __tmp_48),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn stable_sort_generic_79(
    first: ParameterObject<RandomAccessIterator<*mut Rec>>,
    last: ParameterObject<RandomAccessIterator<*mut Rec>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Rec>>, LvalueRef<Const<Rec>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*mut Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*mut Rec>;
    {
        temporary!(__tmp_49: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<*mut Rec> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_49,
                Constructor::construct(&raw mut __tmp_49, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_50,
                Constructor::construct(&raw mut __tmp_50, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<fn(LvalueRef<Const<Rec>>, LvalueRef<Const<Rec>>) -> bool> =
                        &mut comp;
                },
                |a: LvalueRef<Const<*mut Rec>>, b: LvalueRef<Const<*mut Rec>>| -> bool {
                    let a = a.as_ptr() as *const *mut Rec;
                    let b = b.as_ptr() as *const *mut Rec;
                    return {
                        let _a: *const Rec = *a;
                        let _b: *const Rec = *b;
                        (*comp).call(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn ref_74(object: LvalueRef<i32>) -> *mut i32 {
    let object = object.as_ptr() as *mut i32;
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn cref_70(object: LvalueRef<Const<Vec<libc::c_char>>>) -> *mut Vec<libc::c_char> {
    let object = object.as_ptr() as *const Vec<libc::c_char>;
    return (object).bind_lvalue_const().as_ptr() as *mut Vec<libc::c_char>;
}
pub unsafe fn allocator_allocate_80(
    self_: LvalueRef<CxxAllocator<Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Rec>;
    return <CxxAllocator<Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_81(
    self_: LvalueRef<CxxAllocator<*mut Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Rec>;
    return <CxxAllocator<*mut Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_82(
    self_: LvalueRef<CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (LvalueRef<Vec<libc::c_char>>, i32) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>;
    return <CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_83(_a0: LvalueRef<Const<CxxAllocator<Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Rec>() as u64) as usize;
}
pub unsafe fn allocator_max_size_84(_a0: LvalueRef<Const<CxxAllocator<*mut Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut Rec>() as u64) as usize;
}
pub unsafe fn allocator_max_size_85(
    _a0: LvalueRef<Const<CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(LvalueRef<Vec<libc::c_char>>, i32)>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_86(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: LvalueRef<Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write((args).bind_lvalue().as_ptr());
        __p
    };
}
pub unsafe fn allocator_construct_87(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: *mut Rec,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    let args = args.as_ptr() as *const Rec;
    {
        let __p: *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_88(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: RvalueRef<*mut Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *mut *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_89(
    _a0: LvalueRef<CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>>,
    mut object: *mut (LvalueRef<Vec<libc::c_char>>, i32),
    args: RvalueRef<(LvalueRef<Vec<libc::c_char>>, i32)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>;
    let args = args.as_ptr() as *mut (LvalueRef<Vec<libc::c_char>>, i32);
    {
        let __p: *mut (LvalueRef<Vec<libc::c_char>>, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_90(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: *mut Rec,
    args: RvalueRef<Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    let args = args.as_ptr() as *mut Rec;
    {
        let __p: *mut Rec = (object as *mut ::libc::c_void).cast();
        Rec::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_91(_a0: LvalueRef<CxxAllocator<Rec>>, mut object: *mut Rec) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_92(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
}
pub unsafe fn allocator_destroy_93(
    _a0: LvalueRef<CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>>,
    mut object: *mut (LvalueRef<Vec<libc::c_char>>, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>;
}
pub unsafe fn vector_reserve_range_94(
    self_: LvalueRef<CxxVector<*mut Rec>>,
    first: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    last: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    mut _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<*mut Rec>;
    let first = first.as_ptr() as *const RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *const RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_51: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        CxxVector::reserve(
            (self_).bind_lvalue(),
            ({
                temporary!(
                    __tmp_51,
                    Constructor::construct(&raw mut __tmp_51, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_52,
                    Constructor::construct(&raw mut __tmp_52, ((last).bind_lvalue_const(),))
                );
                distance_78(
                    ParameterObject::bind(&mut __tmp_51),
                    ParameterObject::bind(&mut __tmp_52),
                )
            }) as usize,
        )
    };
}
pub unsafe fn vector_construct_values_72(
    __return: *mut CxxVector<*mut Rec>,
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    allocator: LvalueRef<Const<CxxAllocator<*mut Rec>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Rec>;
    object!(
        result,
        CxxVector<*mut Rec>,
        |result| Constructor::construct(result, ((allocator).bind_lvalue_const(),))
    );
    vector_reserve_range_94(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(first),
        LvalueRef::bind(last),
        ForwardIteratorTag,
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                (<LvalueRef<Rec>>::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Rec)),
                ),),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>,
        (LvalueRef<Vec<libc::c_char>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (LvalueRef<Vec<libc::c_char>>, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>>,
        p: *mut (LvalueRef<Vec<libc::c_char>>, i32),
        __args: (LvalueRef<Vec<libc::c_char>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(LvalueRef<Vec<libc::c_char>>, i32)>;
        let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut (LvalueRef<Vec<libc::c_char>>, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write(((args_2).bind_lvalue(), *args_3));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, *mut i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, *mut i32) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, *mut i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    type IndirectionResult = LvalueRef<(i32, (*mut Rec, i32))>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, (*mut Rec, i32))> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, (*mut Rec, i32)))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl ConversionFunction<*mut Self> for Rec {
    unsafe fn convert(__return: *mut *mut Self, from: RvalueRef<Self>) {
        let from = from.as_ptr() as *mut Self;
        __return.write((from).bind_lvalue().as_ptr());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_reference_wrapper_int____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__std_pair_Rec_ptr__int____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Rec::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<*mut Rec>, (LvalueRef<Rec>,), OrphanRuleMarker>
    for *mut Rec
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<*mut Rec>>,
        p: *mut *mut Rec,
        __args: (LvalueRef<Rec>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<*mut Rec>;
        let args = args.as_ptr() as *mut Rec;
        &({
            let __p: *mut *mut Rec = (p as *mut ::libc::c_void).cast();
            (__p).write((args).bind_lvalue().as_ptr());
            __p
        });
    }
}
impl CopyAssignable for std_tuple_const_char_ptr__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char_ptr__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_char_ptr__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char_ptr__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char__ref__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_basic_string_char__ref__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char__ref__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_basic_string_char__ref__int_ref_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_1);
    std::cell::LazyCell::force(&*&raw const value_2);
}
