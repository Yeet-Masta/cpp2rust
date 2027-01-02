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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: *const [ libc::c_char ; 2] , rest: RvalueRef<i32 >, ) { let rest =  rest.as_ptr() as *mut i32  ; std___cpp2rust_tuple_elements_1__int_::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write({ let mut __tmp_0 = { ( * first ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_0  , (0..).take_while(|&i| *(__tmp_0 ).add(i) != 0).count() + 1).to_vec() } ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).element).write(std::mem::replace( &mut ( * _a0 ) . element  , vec![0]) ); } }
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
pub static mut value_1: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: *const [libc::c_char; 2],
        values_1: RvalueRef<i32>,
    ) {
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , values_0 , RvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_basic_string_char___int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub __elements : std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ , }
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        let other =  other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__swap_32_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
    }
    unsafe fn __assign_moved_30_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this =  this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        let other =  other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        {
            match (
                ((__cpp2rust_element_2(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                ((__cpp2rust_element_2(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
            ) {
                (__tmp_1, __tmp_2) => {
                    (*__tmp_2) = std::mem::replace(&mut (*__tmp_1), vec![0]);
                }
            };
            (*((__cpp2rust_element_3(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_3(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
        };
    }
    unsafe fn __swap_32_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this =  this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        let other =  other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        {
            swap(
                ((__cpp2rust_element_2(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>)
                    .bind_lvalue(),
                ((__cpp2rust_element_2(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>)
                    .bind_lvalue(),
            );
            swap(
                ((__cpp2rust_element_3(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_3(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
            )
        };
    }
}
impl MoveAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>
    {
        let this =  this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        let other =  other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_moved_30_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_6(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t =  t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    return LvalueRef::bind(
        (__cpp2rust_element_4(LvalueRef::bind(&(*t).__elements))).as_ptr()
            as *const Vec<libc::c_char>,
    );
}
pub unsafe fn get_7(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<i32>> {
    let t =  t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    return LvalueRef::bind(
        (__cpp2rust_element_5(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32,
    );
}
pub unsafe fn __cpp2rust_tuple_equal_8(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    {
        return ((&(*((get_6(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
            == (&(*((get_6(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>))))
            && (__cpp2rust_tuple_equal_9(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_9(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    {
        return ((*((get_7(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((get_7(LvalueRef::bind(b))).as_ptr() as *const i32)))
            && (__cpp2rust_tuple_equal_10(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_10(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_11(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    return __cpp2rust_tuple_equal_8(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_element_order_12(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_element_order_13(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_14(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    {
        let mut order: libcc2rs::StrongOrdering = {
            let _a: *const Vec<libc::c_char> =
                (get_6(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>;
            let _b: *const Vec<libc::c_char> =
                (get_6(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>;
            __cpp2rust_element_order_12(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        return __cpp2rust_tuple_order_15(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_15(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    {
        let mut order: libcc2rs::StrongOrdering = {
            let _a: *const i32 = (get_7(LvalueRef::bind(a))).as_ptr() as *const i32;
            let _b: *const i32 = (get_7(LvalueRef::bind(b))).as_ptr() as *const i32;
            __cpp2rust_element_order_13(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        return __cpp2rust_tuple_order_16(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_16(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    {
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_17(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let b =  b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    return __cpp2rust_tuple_order_14(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return Box::leak(Box::new(std::mem::replace(&mut (*args), vec![0])))
            as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_21(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_22(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return __cpp2rust_new_node_18(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_23(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return __cpp2rust_new_node_19(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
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
pub unsafe fn __cpp2rust_delete_25(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_27(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_30(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_31(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_32(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let other = other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_33(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_34(
    a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    b: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let a = a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_35(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = a.as_ptr() as *mut CxxAllocator<i32>;
    let b = b.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_equal_36(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let mut i : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
    let mut j : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
    'loop_: while {
        temporary!(__tmp_3: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_3 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_4 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }))
    } {
        if ! (   (&( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) )   ) { return false ;
}
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut i ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut j ) , ) ;
    }
    return {
        temporary!(__tmp_5: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_5 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_6 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        })
    };
}
pub unsafe fn __cpp2rust_equal_38(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_7: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_7 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        })) && (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_8 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        }))
    } {
        if !((*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            == (*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_9: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_9 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_10 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
        })
    };
}
pub unsafe fn __cpp2rust_three_way_40(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_three_way_41(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_compare_42(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let mut i : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
    let mut j : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
    'loop_: while {
        temporary!(__tmp_11: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_12: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_11 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_12 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_12))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = {
            let _a: *const Vec<libc::c_char>  = & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
            let _b: *const Vec<libc::c_char>  = & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
            __cpp2rust_three_way_40(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut i ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut j ) , ) ;
    }
    return if {
        temporary!(__tmp_13: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_13 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_13))
        })
    } {
        libcc2rs::STRONG_ORDERING_GREATER
    } else {
        if {
            temporary!(__tmp_14: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
                temporary!(__tmp_14 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
                operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_14))
            })
        } {
            libcc2rs::STRONG_ORDERING_LESS
        } else {
            libcc2rs::STRONG_ORDERING_EQUAL
        }
    };
}
pub unsafe fn __cpp2rust_compare_43(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_15: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_15 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_15))
        })) && (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_16 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_16))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = {
            let _a: *const i32 = &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const i32));
            let _b: *const i32 = &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const i32));
            __cpp2rust_three_way_41(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
        if !(libcc2rs::is_eq(order)) {
            return order;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return if {
        temporary!(__tmp_17: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_17 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_17))
        })
    } {
        libcc2rs::STRONG_ORDERING_GREATER
    } else {
        if {
            temporary!(__tmp_18: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
                temporary!(
                    __tmp_18 = std_list_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*b)
                    ),)
                );
                operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_18))
            })
        } {
            libcc2rs::STRONG_ORDERING_LESS
        } else {
            libcc2rs::STRONG_ORDERING_EQUAL
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; return LvalueRef ::bind ( & mut ( * ( * ( * this ) . __slots_ . offset ( (   ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ )   ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this =  this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( (   ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ )   ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_eq_44(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ;
    return ((*a).__position_) == ((*b).__position_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>  ; (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() );   { let _first: *const Vec<libc::c_char>  = (  * values   ).begin() ; let _last: *const Vec<libc::c_char>  = (  * values   ).end() ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other =  other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); __cpp2rust_copied_26 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
  { let __object = this ; let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(__object) , _first , _last , ) }   ;
} pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other =  other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this =  this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return   { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , ) }   ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this =  this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return   { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) }   ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return ( * this ) . size_ ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let value =  value.as_ptr() as *const Vec<libc::c_char>  ;   { let __object = this ; let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(__object) , _value , ) }   ;
} pub unsafe fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ;   { let __object = this ; let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(__object) , _value , ) }   ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;   { let _value: *mut Vec<libc::c_char>  =   * ( * this ) . slots_ . offset ( (   ( ( * this ) . first_ ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize )   ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) }   ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; 'loop_: while   ( ( * this ) . size_ ) > ( 0_usize )   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
  { let _a: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _b: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_swap_allocators_34 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   ;
} unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; __cpp2rust_delete_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; swap((& mut ( * this ) . slots_ ).bind_lvalue(), (& mut ( * other ) . slots_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . first_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . first_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_19: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_19 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_44 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_19 ) , ) }   ) } { 'for_body: { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this =  this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   ( ( * this ) . size_ ) < ( ( * this ) . capacity_ )   { ;
return ;
;
} let mut capacity : usize = if   ( ( * this ) . capacity_ ) == ( 0_usize )   { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut Vec<libc::c_char> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut Vec<libc::c_char> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( ( * this ) . size_ )   { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) =   * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( i )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize )   ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} unsafe fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut Vec<libc::c_char> { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_element_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut Vec<libc::c_char> { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_element_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; 'loop_: while   ( first ) != ( last )   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} } unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; 'loop_: while ! (   { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this =  this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   ( this ) != (   other   )   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_30 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_32 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn operator_eq_45(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return (   ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * a ) ) , ) ) == ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * b ) ) , ) )   ) && ( __cpp2rust_equal_36 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_cmp_46(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return __cpp2rust_compare_42(LvalueRef::bind(a), LvalueRef::bind(b));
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
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_47(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_20: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_20 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(__object),
                    _position,
                    _first,
                    _last,
                )
            }
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_list_int__std_allocator_int__;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_27(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_21: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_21 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).end_ = Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link;
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return (*this).size_;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_,
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        swap(
            (&mut (*this).end_).bind_lvalue(),
            (&mut (*other).end_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        {
            let _a: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _b: *mut CxxAllocator<i32> = &mut (*other).allocator_;
            __cpp2rust_swap_allocators_35(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_25(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            swap(
                (&mut (*this).end_).bind_lvalue(),
                (&mut (*other).end_).bind_lvalue(),
            );
            swap(
                ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let mut position: std___cpp2rust_list_iterator_int__false_ =
                std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut (*other)));
            'loop_: while {
                temporary!(__tmp_22: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                !({
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_22 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                            &raw mut (*other)
                        ),)
                    );
                    operator_eq_47(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_22))
                })
            } {
                'for_body: {
                    std_list_int__std_allocator_int__::push_back_45(
                        LvalueRef::bind(this),
                        RvalueRef::bind(
                            &mut (*((std___cpp2rust_list_iterator_int__false_::operator_deref(
                                LvalueRef::bind(&raw const position),
                            ))
                            .as_ptr() as *mut i32)),
                        ),
                    );
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    pub unsafe fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_39(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(
                            &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(&raw const first),
                            ))
                            .as_ptr() as *const i32))
                        ),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_node_20(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_21(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) != (other) {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_31(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_33(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                swap(
                    (&mut (*this).end_).bind_lvalue(),
                    (&mut (*other).end_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std_list_int__std_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_48(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    return ((std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*a))))
        == (std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*b)))))
        && (__cpp2rust_equal_38(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_cmp_49(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    return __cpp2rust_compare_43(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn run_50(v: ParameterObject<CxxVector<CxxVector<i32>>>) {
    let v = v.as_ptr() as *mut CxxVector<CxxVector<i32>>;
    object!(x, CxxVector<i32>, |x| Constructor::construct(
        x,
        ((&mut *(*v).element(1_usize)).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_27: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_24 = {
                (match (
                    temporary!(__tmp_26, {
                        let __it = (temporary!(__tmp_27 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_28 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_26, (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<CxxVector<i32>>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<CxxVector<i32>>,
                ) {
                    (__tmp_25, __tmp_29) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_25).bind_lvalue_const(),
                            (__tmp_29).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_24);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_23,) => {
                (*__tmp_23).put(
                    ({
                        temporary!(__tmp_30 = (*v).begin());
                        temporary!(__tmp_31 = (*v).end());
                        count_51(
                            ParameterObject::bind(&mut __tmp_30),
                            ParameterObject::bind(&mut __tmp_31),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_36: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_33 = {
                (match (
                    temporary!(__tmp_35, {
                        let __it = (temporary!(__tmp_36 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_37 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_35, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_35).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_35).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<CxxVector<i32>>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<CxxVector<i32>>,
                ) {
                    (__tmp_34, __tmp_38) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_34).bind_lvalue_const(),
                            (__tmp_38).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_33);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_32,) => {
                (*__tmp_32).put(
                    (match (
                        temporary!(__tmp_40, {
                            temporary!(__tmp_41 = (*v).begin());
                            temporary!(__tmp_42 = (*v).end());
                            min_element_52(
                                &raw mut __tmp_40,
                                ParameterObject::bind(&mut __tmp_41),
                                ParameterObject::bind(&mut __tmp_42),
                            )
                        }) as *const RandomAccessIterator<CxxVector<i32>>,
                        temporary!(__tmp_44 = (*v).begin())
                            as *const RandomAccessIterator<CxxVector<i32>>,
                    ) {
                        (__tmp_39, __tmp_43) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_39).bind_lvalue_const(),
                                (__tmp_43).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_48 = {
            is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_48);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_47,) => {
            (*__tmp_47).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_47)
        }
    } as *mut Stream,)
    {
        (__tmp_46,) => {
            (*__tmp_46).put(is_gteq(CxxVector::compare_three_way(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            )));
            &raw mut (*__tmp_46)
        }
    } as *mut Stream,)
    {
        (__tmp_45,) => {
            (*__tmp_45).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_49: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_49 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_50 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut CxxVector<i32> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const CxxVector<i32>;
                let __b = __at(__y) as *const CxxVector<i32>;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_53: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_54: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_51,
                Constructor::construct(
                    &raw mut __tmp_51,
                    ((temporary!(__tmp_52, {
                        let __it = (temporary!(__tmp_53 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_54 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_52, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_52, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_52).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_52).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_52).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_52).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_55,
                Constructor::construct(
                    &raw mut __tmp_55,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_58: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_57,) => {
                    (*__tmp_57).put({
                        temporary!(__tmp_58 = (*v).begin());
                        temporary!(__tmp_59 = (*v).end());
                        binary_search_53(
                            ParameterObject::bind(&mut __tmp_58),
                            ParameterObject::bind(&mut __tmp_59),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_57)
                }
            } as *mut Stream,)
            {
                (__tmp_56,) => {
                    (*__tmp_56).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_54(v: ParameterObject<CxxVector<CxxVector<Vec<libc::c_char>>>>) {
    let v = v.as_ptr() as *mut CxxVector<CxxVector<Vec<libc::c_char>>>;
    object!(x, CxxVector<Vec<libc::c_char>>, |x| Constructor::construct(
        x,
        ((&mut *(*v).element(1_usize)).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_64: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_63: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_67: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_61 = {
                (match (
                    temporary!(__tmp_63, {
                        let __it = (temporary!(__tmp_64 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_65 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_63, (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
                    &mut ((*v).begin())
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
                ) {
                    (__tmp_62, __tmp_66) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_62).bind_lvalue_const(),
                            (__tmp_66).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_61);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_60,) => {
                (*__tmp_60).put(
                    ({
                        temporary!(__tmp_67 = (*v).begin());
                        temporary!(__tmp_68 = (*v).end());
                        count_55(
                            ParameterObject::bind(&mut __tmp_67),
                            ParameterObject::bind(&mut __tmp_68),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_73: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_78: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_79: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_77: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_70 = {
                (match (
                    temporary!(__tmp_72, {
                        let __it = (temporary!(__tmp_73 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_74 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_72, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_72).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_72).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
                    &mut ((*v).begin())
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
                ) {
                    (__tmp_71, __tmp_75) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_71).bind_lvalue_const(),
                            (__tmp_75).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_70);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_69,) => {
                (*__tmp_69).put(
                    (match (
                        temporary!(__tmp_77, {
                            temporary!(__tmp_78 = (*v).begin());
                            temporary!(__tmp_79 = (*v).end());
                            min_element_56(
                                &raw mut __tmp_77,
                                ParameterObject::bind(&mut __tmp_78),
                                ParameterObject::bind(&mut __tmp_79),
                            )
                        })
                            as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
                        temporary!(__tmp_81 = (*v).begin())
                            as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
                    ) {
                        (__tmp_76, __tmp_80) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_76).bind_lvalue_const(),
                                (__tmp_80).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_85 = {
            is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_85);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_84,) => {
            (*__tmp_84).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_84)
        }
    } as *mut Stream,)
    {
        (__tmp_83,) => {
            (*__tmp_83).put(is_gteq(CxxVector::compare_three_way(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            )));
            &raw mut (*__tmp_83)
        }
    } as *mut Stream,)
    {
        (__tmp_82,) => {
            (*__tmp_82).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_86: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_87: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_86 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_87 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut CxxVector<Vec<libc::c_char>> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const CxxVector<Vec<libc::c_char>>;
                let __b = __at(__y) as *const CxxVector<Vec<libc::c_char>>;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_90: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_89: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_92: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_88,
                Constructor::construct(
                    &raw mut __tmp_88,
                    ((temporary!(__tmp_89, {
                        let __it = (temporary!(__tmp_90 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_91 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_89, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_89, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_89).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_89).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_89).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_89).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_92,
                Constructor::construct(
                    &raw mut __tmp_92,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_95: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_94,) => {
                    (*__tmp_94).put({
                        temporary!(__tmp_95 = (*v).begin());
                        temporary!(__tmp_96 = (*v).end());
                        binary_search_57(
                            ParameterObject::bind(&mut __tmp_95),
                            ParameterObject::bind(&mut __tmp_96),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_94)
                }
            } as *mut Stream,)
            {
                (__tmp_93,) => {
                    (*__tmp_93).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_58(v: ParameterObject<CxxVector<(Vec<libc::c_char>, i32)>>) {
    let v = v.as_ptr() as *mut CxxVector<(Vec<libc::c_char>, i32)>;
    object!(x, (Vec<libc::c_char>, i32), |x| Constructor::construct(
        x,
        ((&mut *(*v).element(1_usize)).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_101: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_102: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_100: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_104: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_105: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_98 = {
                (match (
                    temporary!(__tmp_100, {
                        let __it = (temporary!(__tmp_101 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_102 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_100, (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>,
                ) {
                    (__tmp_99, __tmp_103) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_99).bind_lvalue_const(),
                            (__tmp_103).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_98);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_97,) => {
                (*__tmp_97).put(
                    ({
                        temporary!(__tmp_104 = (*v).begin());
                        temporary!(__tmp_105 = (*v).end());
                        count_59(
                            ParameterObject::bind(&mut __tmp_104),
                            ParameterObject::bind(&mut __tmp_105),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_110: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_111: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_109: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_115: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_116: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_114: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_118: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_107 = {
                (match (
                    temporary!(__tmp_109, {
                        let __it = (temporary!(__tmp_110 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_111 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_109, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_109).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_109).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>,
                ) {
                    (__tmp_108, __tmp_112) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_108).bind_lvalue_const(),
                            (__tmp_112).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_107);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_106,) => {
                (*__tmp_106).put(
                    (match (
                        temporary!(__tmp_114, {
                            temporary!(__tmp_115 = (*v).begin());
                            temporary!(__tmp_116 = (*v).end());
                            min_element_60(
                                &raw mut __tmp_114,
                                ParameterObject::bind(&mut __tmp_115),
                                ParameterObject::bind(&mut __tmp_116),
                            )
                        })
                            as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>,
                        temporary!(__tmp_118 = (*v).begin())
                            as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>,
                    ) {
                        (__tmp_113, __tmp_117) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_113).bind_lvalue_const(),
                                (__tmp_117).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_122 = {
            LessThanComparable::is_less(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            )
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_122);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_121,) => {
            (*__tmp_121).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_121)
        }
    } as *mut Stream,)
    {
        (__tmp_120,) => {
            (*__tmp_120).put(!LessThanComparable::is_less(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_120)
        }
    } as *mut Stream,)
    {
        (__tmp_119,) => {
            (*__tmp_119).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_123: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_124: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_123 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_124 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut (Vec<libc::c_char>, i32) {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const (Vec<libc::c_char>, i32);
                let __b = __at(__y) as *const (Vec<libc::c_char>, i32);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_127: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_128: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_126: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_125: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_129: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_125,
                Constructor::construct(
                    &raw mut __tmp_125,
                    ((temporary!(__tmp_126, {
                        let __it = (temporary!(__tmp_127 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_128 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_126, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_126, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_126).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_126).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_126).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_126).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_129,
                Constructor::construct(
                    &raw mut __tmp_129,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_132: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_133: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_131,) => {
                    (*__tmp_131).put({
                        temporary!(__tmp_132 = (*v).begin());
                        temporary!(__tmp_133 = (*v).end());
                        binary_search_61(
                            ParameterObject::bind(&mut __tmp_132),
                            ParameterObject::bind(&mut __tmp_133),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_131)
                }
            } as *mut Stream,)
            {
                (__tmp_130,) => {
                    (*__tmp_130).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_62(v: ParameterObject<CxxVector<(i32, Vec<libc::c_char>)>>) {
    let v = v.as_ptr() as *mut CxxVector<(i32, Vec<libc::c_char>)>;
    object!(x, (i32, Vec<libc::c_char>), |x| Constructor::construct(
        x,
        ((&mut *(*v).element(1_usize)).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_138: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_139: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_137: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_141: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_142: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_135 = {
                (match (
                    temporary!(__tmp_137, {
                        let __it = (temporary!(__tmp_138 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_139 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_137, (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>,
                ) {
                    (__tmp_136, __tmp_140) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_136).bind_lvalue_const(),
                            (__tmp_140).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_135);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_134,) => {
                (*__tmp_134).put(
                    ({
                        temporary!(__tmp_141 = (*v).begin());
                        temporary!(__tmp_142 = (*v).end());
                        count_63(
                            ParameterObject::bind(&mut __tmp_141),
                            ParameterObject::bind(&mut __tmp_142),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_147: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_148: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_146: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_152: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_153: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_151: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_155: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_144 = {
                (match (
                    temporary!(__tmp_146, {
                        let __it = (temporary!(__tmp_147 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_148 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_146, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_146).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_146).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>,
                ) {
                    (__tmp_145, __tmp_149) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_145).bind_lvalue_const(),
                            (__tmp_149).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_144);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_143,) => {
                (*__tmp_143).put(
                    (match (
                        temporary!(__tmp_151, {
                            temporary!(__tmp_152 = (*v).begin());
                            temporary!(__tmp_153 = (*v).end());
                            min_element_64(
                                &raw mut __tmp_151,
                                ParameterObject::bind(&mut __tmp_152),
                                ParameterObject::bind(&mut __tmp_153),
                            )
                        })
                            as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>,
                        temporary!(__tmp_155 = (*v).begin())
                            as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>,
                    ) {
                        (__tmp_150, __tmp_154) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_150).bind_lvalue_const(),
                                (__tmp_154).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_159 = {
            LessThanComparable::is_less(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            )
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_159);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_158,) => {
            (*__tmp_158).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_158)
        }
    } as *mut Stream,)
    {
        (__tmp_157,) => {
            (*__tmp_157).put(!LessThanComparable::is_less(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_157)
        }
    } as *mut Stream,)
    {
        (__tmp_156,) => {
            (*__tmp_156).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_160: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_161: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_160 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_161 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut (i32, Vec<libc::c_char>) {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const (i32, Vec<libc::c_char>);
                let __b = __at(__y) as *const (i32, Vec<libc::c_char>);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_164: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_165: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_163: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_162: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_166: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_162,
                Constructor::construct(
                    &raw mut __tmp_162,
                    ((temporary!(__tmp_163, {
                        let __it = (temporary!(__tmp_164 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_165 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_163, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_163, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_163).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_163).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_163).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_163).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_166,
                Constructor::construct(
                    &raw mut __tmp_166,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_169: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_170: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_168,) => {
                    (*__tmp_168).put({
                        temporary!(__tmp_169 = (*v).begin());
                        temporary!(__tmp_170 = (*v).end());
                        binary_search_65(
                            ParameterObject::bind(&mut __tmp_169),
                            ParameterObject::bind(&mut __tmp_170),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_168)
                }
            } as *mut Stream,)
            {
                (__tmp_167,) => {
                    (*__tmp_167).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_66(v: ParameterObject<CxxVector<[Vec<libc::c_char>; 2]>>) {
    let v = v.as_ptr() as *mut CxxVector<[Vec<libc::c_char>; 2]>;
    object!(x, [Vec<libc::c_char>; 2], |x| Constructor::construct(
        x,
        ((&raw const *(&mut *(*v).element(1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_175: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_176: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_174: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_178: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_179: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_172 = {
                (match (
                    temporary!(__tmp_174, {
                        let __it = (temporary!(__tmp_175 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_176 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_174, (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>,
                ) {
                    (__tmp_173, __tmp_177) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_173).bind_lvalue_const(),
                            (__tmp_177).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_172);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_171,) => {
                (*__tmp_171).put(
                    ({
                        temporary!(__tmp_178 = (*v).begin());
                        temporary!(__tmp_179 = (*v).end());
                        count_67(
                            ParameterObject::bind(&mut __tmp_178),
                            ParameterObject::bind(&mut __tmp_179),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_184: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_185: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_183: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_189: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_190: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_188: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_192: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_181 = {
                (match (
                    temporary!(__tmp_183, {
                        let __it = (temporary!(__tmp_184 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_185 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_183, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_183).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_183).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>,
                ) {
                    (__tmp_182, __tmp_186) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_182).bind_lvalue_const(),
                            (__tmp_186).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_181);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_180,) => {
                (*__tmp_180).put(
                    (match (
                        temporary!(__tmp_188, {
                            temporary!(__tmp_189 = (*v).begin());
                            temporary!(__tmp_190 = (*v).end());
                            min_element_68(
                                &raw mut __tmp_188,
                                ParameterObject::bind(&mut __tmp_189),
                                ParameterObject::bind(&mut __tmp_190),
                            )
                        })
                            as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>,
                        temporary!(__tmp_192 = (*v).begin())
                            as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>,
                    ) {
                        (__tmp_187, __tmp_191) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_187).bind_lvalue_const(),
                                (__tmp_191).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_196 = {
            is_lt(array_three_way(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_196);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_195,) => {
            (*__tmp_195).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_195)
        }
    } as *mut Stream,)
    {
        (__tmp_194,) => {
            (*__tmp_194).put(is_gteq(array_three_way(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            )));
            &raw mut (*__tmp_194)
        }
    } as *mut Stream,)
    {
        (__tmp_193,) => {
            (*__tmp_193).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_197: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_198: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_197 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_198 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut [Vec<libc::c_char>; 2] {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const [Vec<libc::c_char>; 2];
                let __b = __at(__y) as *const [Vec<libc::c_char>; 2];
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_201: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_202: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_200: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_199: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_203: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_199,
                Constructor::construct(
                    &raw mut __tmp_199,
                    ((temporary!(__tmp_200, {
                        let __it = (temporary!(__tmp_201 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_202 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_200, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_200, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_200).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_200).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_200).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_200).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_203,
                Constructor::construct(
                    &raw mut __tmp_203,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_206: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_207: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_205,) => {
                    (*__tmp_205).put({
                        temporary!(__tmp_206 = (*v).begin());
                        temporary!(__tmp_207 = (*v).end());
                        binary_search_69(
                            ParameterObject::bind(&mut __tmp_206),
                            ParameterObject::bind(&mut __tmp_207),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_205)
                }
            } as *mut Stream,)
            {
                (__tmp_204,) => {
                    (*__tmp_204).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_70(v: ParameterObject<CxxVector<[i32; 2]>>) {
    let v = v.as_ptr() as *mut CxxVector<[i32; 2]>;
    object!(x, [i32; 2], |x| Constructor::construct(
        x,
        ((&raw const *(&mut *(*v).element(1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_212: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_213: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_211: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_215: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_216: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_209 = {
                (match (
                    temporary!(__tmp_211, {
                        let __it = (temporary!(__tmp_212 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_213 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_211, (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<[i32; 2]>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<[i32; 2]>,
                ) {
                    (__tmp_210, __tmp_214) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_210).bind_lvalue_const(),
                            (__tmp_214).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_209);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_208,) => {
                (*__tmp_208).put(
                    ({
                        temporary!(__tmp_215 = (*v).begin());
                        temporary!(__tmp_216 = (*v).end());
                        count_71(
                            ParameterObject::bind(&mut __tmp_215),
                            ParameterObject::bind(&mut __tmp_216),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_221: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_222: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_220: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_226: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_227: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_225: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_229: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_218 = {
                (match (
                    temporary!(__tmp_220, {
                        let __it = (temporary!(__tmp_221 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_222 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_220, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_220).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_220).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<[i32; 2]>,
                    &mut ((*v).begin()) as *const RandomAccessIterator<[i32; 2]>,
                ) {
                    (__tmp_219, __tmp_223) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_219).bind_lvalue_const(),
                            (__tmp_223).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_218);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_217,) => {
                (*__tmp_217).put(
                    (match (
                        temporary!(__tmp_225, {
                            temporary!(__tmp_226 = (*v).begin());
                            temporary!(__tmp_227 = (*v).end());
                            min_element_72(
                                &raw mut __tmp_225,
                                ParameterObject::bind(&mut __tmp_226),
                                ParameterObject::bind(&mut __tmp_227),
                            )
                        }) as *const RandomAccessIterator<[i32; 2]>,
                        temporary!(__tmp_229 = (*v).begin())
                            as *const RandomAccessIterator<[i32; 2]>,
                    ) {
                        (__tmp_224, __tmp_228) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_224).bind_lvalue_const(),
                                (__tmp_228).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_233 = {
            is_lt(array_three_way(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_233);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_232,) => {
            (*__tmp_232).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_232)
        }
    } as *mut Stream,)
    {
        (__tmp_231,) => {
            (*__tmp_231).put(is_gteq(array_three_way(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            )));
            &raw mut (*__tmp_231)
        }
    } as *mut Stream,)
    {
        (__tmp_230,) => {
            (*__tmp_230).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_234: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_235: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_234 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_235 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut [i32; 2] {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const [i32; 2];
                let __b = __at(__y) as *const [i32; 2];
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_238: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_239: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_237: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_236: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_240: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_236,
                Constructor::construct(
                    &raw mut __tmp_236,
                    ((temporary!(__tmp_237, {
                        let __it = (temporary!(__tmp_238 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_239 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_237, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_237, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_237).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_237).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_237).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_237).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_240,
                Constructor::construct(
                    &raw mut __tmp_240,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_243: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_244: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_242,) => {
                    (*__tmp_242).put({
                        temporary!(__tmp_243 = (*v).begin());
                        temporary!(__tmp_244 = (*v).end());
                        binary_search_73(
                            ParameterObject::bind(&mut __tmp_243),
                            ParameterObject::bind(&mut __tmp_244),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_242)
                }
            } as *mut Stream,)
            {
                (__tmp_241,) => {
                    (*__tmp_241).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_74(
    v: ParameterObject<
        CxxVector<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) {
    let v = v.as_ptr()
        as *mut CxxVector<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let mut x: std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ =
        (*(*v).element(1_usize)).clone();
    let _dtor_x = DestroyGuard::new(&raw mut x);
    {
        temporary!(__tmp_249: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_250: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_248: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_252: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_253: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_246 = {
                ( match ( temporary!(__tmp_248, {let __it = (temporary!(__tmp_249 = (  * v   ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_250 = (  * v   ).end() )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ( &x  ).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct( &raw mut __tmp_248 , (__it.bind_rvalue(),));} ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>  ,  & mut ((  * v   ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>  ,) { (__tmp_247, __tmp_251,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_247 ).bind_lvalue_const(), (__tmp_251 ).bind_lvalue_const()); __r} } } ) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_246);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_245,) => {
                (*__tmp_245).put(
                    ({
                        temporary!(__tmp_252 = (*v).begin());
                        temporary!(__tmp_253 = (*v).end());
                        count_75(
                            ParameterObject::bind(&mut __tmp_252),
                            ParameterObject::bind(&mut __tmp_253),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_258: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_259: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_257: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_263: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_264: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_262: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_266: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_255 = {
                ( match ( temporary!(__tmp_257, {let __it = (temporary!(__tmp_258 = (  * v   ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_259 = (  * v   ).end() )).bind_parameter_object().as_ptr(); Constructor::construct( &raw mut __tmp_257 , (__it.bind_lvalue_const(),)); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if LessThanComparable::is_less( Indirection::indirection((&raw mut __tmp_257).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { CopyAssignable::copy_assign((&raw mut __tmp_257).bind_lvalue(), __it.bind_lvalue_const()); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } }} ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>  ,  & mut ((  * v   ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>  ,) { (__tmp_256, __tmp_260,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_256 ).bind_lvalue_const(), (__tmp_260 ).bind_lvalue_const()); __r} } } ) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_255);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_254,) => {
                (  * __tmp_254   ).put(   ( match ( temporary!(__tmp_262,   { temporary!(__tmp_263 = (  * v   ).begin() ); temporary!(__tmp_264 = (  * v   ).end() ); min_element_76 ( &raw mut __tmp_262 , ParameterObject::bind(& mut __tmp_263) , ParameterObject::bind(& mut __tmp_264) , ) }   ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>  ,  temporary!(__tmp_266 = (  * v   ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>  ,) { (__tmp_261, __tmp_265,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_261 ).bind_lvalue_const(), (__tmp_265 ).bind_lvalue_const()); __r} } } ) as i64    );
            }
        }
    };
    match (match (match ({
        let mut __tmp_270 = {
            libcc2rs::is_lt({
                let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 0_usize  )) ;
                let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 1_usize  )) ;
                operator_cmp_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
            })
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_270);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_269,) => {
            (  * __tmp_269   ).put(     { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 0_usize  )) ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 2_usize  )) ; operator_eq_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }      );
            &raw mut (*__tmp_269)
        }
    } as *mut Stream,)
    {
        (__tmp_268,) => {
            (  * __tmp_268   ).put(   libcc2rs::is_gteq(   { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 1_usize  )) ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 2_usize  )) ; operator_cmp_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }    )    );
            &raw mut (*__tmp_268)
        }
    } as *mut Stream,)
    {
        (__tmp_267,) => {
            (  * __tmp_267   ).put(     { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = {let __a: *const _ =  &mut *(  * v   ).element( 0_usize  )  ; let __b: *const _ =  &mut *(  * v   ).element( 1_usize  )  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 0_usize  )) ; operator_eq_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }      );
        }
    };
    {
        temporary!(__tmp_271: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_272: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_271 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_272 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  { Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const()).as_ptr() };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| { let __a = __at(__x) as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ; let __b = __at(__y) as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ; if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { std::cmp::Ordering::Less } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal } });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_275: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_276: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_274: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_273: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_277: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_273,
                Constructor::construct(
                    &raw mut __tmp_273,
                    ((temporary!(__tmp_274, {
                        let __it = (temporary!(__tmp_275 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_276 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_274, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_274, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_274).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_274).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_274).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_274).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_277,
                Constructor::construct(
                    &raw mut __tmp_277,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_280: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_281: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_279,) => {
                    (*__tmp_279).put({
                        temporary!(__tmp_280 = (*v).begin());
                        temporary!(__tmp_281 = (*v).end());
                        binary_search_77(
                            ParameterObject::bind(&mut __tmp_280),
                            ParameterObject::bind(&mut __tmp_281),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_279)
                }
            } as *mut Stream,)
            {
                (__tmp_278,) => {
                    (  * __tmp_278   ).put(     { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = {let __a: *const _ =  &mut *(  * v   ).element( 0_usize  )  ; let __b: *const _ =  &mut *(  * v   ).element( 1_usize  )  ; if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(  * v   ).element( 1_usize  )) ; operator_eq_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }      );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_78(
    v : ParameterObject<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let v =  v.as_ptr() as *mut CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    object!(x, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(LvalueRef::bind(& (*(  * v   ).element( 1_usize  )) )));
    {
        temporary!(__tmp_286: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_287: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_285: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_289: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_290: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_283 = {
                ( match ( temporary!(__tmp_285, {let __it = (temporary!(__tmp_286 = (  * v   ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_287 = (  * v   ).end() )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ( &x  ).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct( &raw mut __tmp_285 , (__it.bind_rvalue(),));} ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ,  & mut ((  * v   ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ,) { (__tmp_284, __tmp_288,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_284 ).bind_lvalue_const(), (__tmp_288 ).bind_lvalue_const()); __r} } } ) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_283);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_282,) => {
                (*__tmp_282).put(
                    ({
                        temporary!(__tmp_289 = (*v).begin());
                        temporary!(__tmp_290 = (*v).end());
                        count_79(
                            ParameterObject::bind(&mut __tmp_289),
                            ParameterObject::bind(&mut __tmp_290),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_295: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_296: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_294: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_300: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_301: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_299: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_303: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_292 = {
                ( match ( temporary!(__tmp_294, {let __it = (temporary!(__tmp_295 = (  * v   ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_296 = (  * v   ).end() )).bind_parameter_object().as_ptr(); Constructor::construct( &raw mut __tmp_294 , (__it.bind_lvalue_const(),)); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if LessThanComparable::is_less( Indirection::indirection((&raw mut __tmp_294).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { CopyAssignable::copy_assign((&raw mut __tmp_294).bind_lvalue(), __it.bind_lvalue_const()); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } }} ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ,  & mut ((  * v   ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ,) { (__tmp_293, __tmp_297,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_293 ).bind_lvalue_const(), (__tmp_297 ).bind_lvalue_const()); __r} } } ) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_292);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_291,) => {
                (  * __tmp_291   ).put(   ( match ( temporary!(__tmp_299,   { temporary!(__tmp_300 = (  * v   ).begin() ); temporary!(__tmp_301 = (  * v   ).end() ); min_element_80 ( &raw mut __tmp_299 , ParameterObject::bind(& mut __tmp_300) , ParameterObject::bind(& mut __tmp_301) , ) }   ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ,  temporary!(__tmp_303 = (  * v   ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ,) { (__tmp_298, __tmp_302,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_298 ).bind_lvalue_const(), (__tmp_302 ).bind_lvalue_const()); __r} } } ) as i64    );
            }
        }
    };
    match (match (match ({
        let mut __tmp_307 = {
            libcc2rs::is_lt({
                let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 0_usize  )) ;
                let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 1_usize  )) ;
                operator_cmp_46(LvalueRef::bind(_a), LvalueRef::bind(_b))
            })
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_307);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_306,) => {
            (  * __tmp_306   ).put(     { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 0_usize  )) ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 2_usize  )) ; operator_eq_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }      );
            &raw mut (*__tmp_306)
        }
    } as *mut Stream,)
    {
        (__tmp_305,) => {
            (  * __tmp_305   ).put(   libcc2rs::is_gteq(   { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 1_usize  )) ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 2_usize  )) ; operator_cmp_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }    )    );
            &raw mut (*__tmp_305)
        }
    } as *mut Stream,)
    {
        (__tmp_304,) => {
            (  * __tmp_304   ).put(     { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = {let __a: *const _ =  &mut *(  * v   ).element( 0_usize  )  ; let __b: *const _ =  &mut *(  * v   ).element( 1_usize  )  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 0_usize  )) ; operator_eq_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }      );
        }
    };
    {
        temporary!(__tmp_308: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_309: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_308 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_309 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  { Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const()).as_ptr() };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| { let __a = __at(__x) as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ; let __b = __at(__y) as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ; if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { std::cmp::Ordering::Less } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal } });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_312: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_313: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_311: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_310: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_314: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_310,
                Constructor::construct(
                    &raw mut __tmp_310,
                    ((temporary!(__tmp_311, {
                        let __it = (temporary!(__tmp_312 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_313 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_311, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_311, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_311).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_311).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_311).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_311).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_314,
                Constructor::construct(
                    &raw mut __tmp_314,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_317: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_318: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_316,) => {
                    (*__tmp_316).put({
                        temporary!(__tmp_317 = (*v).begin());
                        temporary!(__tmp_318 = (*v).end());
                        binary_search_81(
                            ParameterObject::bind(&mut __tmp_317),
                            ParameterObject::bind(&mut __tmp_318),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_316)
                }
            } as *mut Stream,)
            {
                (__tmp_315,) => {
                    (  * __tmp_315   ).put(     { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = {let __a: *const _ =  &mut *(  * v   ).element( 0_usize  )  ; let __b: *const _ =  &mut *(  * v   ).element( 1_usize  )  ; if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(  * v   ).element( 1_usize  )) ; operator_eq_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }      );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_82(v: ParameterObject<CxxVector<std_list_int__std_allocator_int__>>) {
    let v = v.as_ptr() as *mut CxxVector<std_list_int__std_allocator_int__>;
    object!(
        x,
        std_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(
            &(*(*v).element(1_usize))
        ))
    );
    {
        temporary!(__tmp_323: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_324: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_322: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_326: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_327: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_320 = {
                (match (
                    temporary!(__tmp_322, {
                        let __it = (temporary!(__tmp_323 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_324 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_322, (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>,
                    &mut ((*v).begin())
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>,
                ) {
                    (__tmp_321, __tmp_325) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_321).bind_lvalue_const(),
                            (__tmp_325).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_320);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_319,) => {
                (*__tmp_319).put(
                    ({
                        temporary!(__tmp_326 = (*v).begin());
                        temporary!(__tmp_327 = (*v).end());
                        count_83(
                            ParameterObject::bind(&mut __tmp_326),
                            ParameterObject::bind(&mut __tmp_327),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_332: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_333: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_331: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_337: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_338: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_336: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_340: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_329 = {
                (match (
                    temporary!(__tmp_331, {
                        let __it = (temporary!(__tmp_332 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_333 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_331, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_331).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_331).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>,
                    &mut ((*v).begin())
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>,
                ) {
                    (__tmp_330, __tmp_334) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_330).bind_lvalue_const(),
                            (__tmp_334).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_329);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_328,) => {
                (*__tmp_328).put(
                    (match (
                        temporary!(__tmp_336, {
                            temporary!(__tmp_337 = (*v).begin());
                            temporary!(__tmp_338 = (*v).end());
                            min_element_84(
                                &raw mut __tmp_336,
                                ParameterObject::bind(&mut __tmp_337),
                                ParameterObject::bind(&mut __tmp_338),
                            )
                        })
                            as *const RandomAccessIterator<std_list_int__std_allocator_int__>,
                        temporary!(__tmp_340 = (*v).begin())
                            as *const RandomAccessIterator<std_list_int__std_allocator_int__>,
                    ) {
                        (__tmp_335, __tmp_339) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_335).bind_lvalue_const(),
                                (__tmp_339).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_344 = {
            libcc2rs::is_lt({
                let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element(0_usize));
                let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element(1_usize));
                operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
            })
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_344);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_343,) => {
            (*__tmp_343).put({
                let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element(0_usize));
                let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element(2_usize));
                operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(_b))
            });
            &raw mut (*__tmp_343)
        }
    } as *mut Stream,)
    {
        (__tmp_342,) => {
            (*__tmp_342).put(libcc2rs::is_gteq({
                let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element(1_usize));
                let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element(2_usize));
                operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }));
            &raw mut (*__tmp_342)
        }
    } as *mut Stream,)
    {
        (__tmp_341,) => {
            (*__tmp_341).put({
                let _a: *const std_list_int__std_allocator_int__ = {
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                };
                let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element(0_usize));
                operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(_b))
            });
        }
    };
    {
        temporary!(__tmp_345: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_346: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_345 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_346 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut std_list_int__std_allocator_int__ {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const std_list_int__std_allocator_int__;
                let __b = __at(__y) as *const std_list_int__std_allocator_int__;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_349: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_350: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_348: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_347: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_351: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_347,
                Constructor::construct(
                    &raw mut __tmp_347,
                    ((temporary!(__tmp_348, {
                        let __it = (temporary!(__tmp_349 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_350 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_348, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_348, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_348).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_348).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_348).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_348).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_351,
                Constructor::construct(
                    &raw mut __tmp_351,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_354: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_355: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_353,) => {
                    (*__tmp_353).put({
                        temporary!(__tmp_354 = (*v).begin());
                        temporary!(__tmp_355 = (*v).end());
                        binary_search_85(
                            ParameterObject::bind(&mut __tmp_354),
                            ParameterObject::bind(&mut __tmp_355),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_353)
                }
            } as *mut Stream,)
            {
                (__tmp_352,) => {
                    (*__tmp_352).put({
                        let _a: *const std_list_int__std_allocator_int__ = {
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        };
                        let _b: *const std_list_int__std_allocator_int__ =
                            &(*(*v).element(1_usize));
                        operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub unsafe fn run_86(
    v: ParameterObject<CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let v = v.as_ptr() as *mut CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    object!(x, CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>, |x| {
        Constructor::construct(x, ((&mut *(*v).element(1_usize)).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_360: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_361: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_359: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_363: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_364: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_357 = {
                (match (
                    temporary!(__tmp_359, {
                        let __it = (temporary!(__tmp_360 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_361 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&x).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct(&raw mut __tmp_359, (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >,
                    &mut ((*v).begin())
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >,
                ) {
                    (__tmp_358, __tmp_362) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_358).bind_lvalue_const(),
                            (__tmp_362).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_357);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_356,) => {
                (*__tmp_356).put(
                    ({
                        temporary!(__tmp_363 = (*v).begin());
                        temporary!(__tmp_364 = (*v).end());
                        count_87(
                            ParameterObject::bind(&mut __tmp_363),
                            ParameterObject::bind(&mut __tmp_364),
                            LvalueRef::bind(&x),
                        )
                    }) as i64,
                );
            }
        }
    };
    {
        temporary!(__tmp_369: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_370: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_368: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_374: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_375: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_373: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_377: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_366 = {
                (match (
                    temporary!(__tmp_368, {
                        let __it = (temporary!(__tmp_369 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_370 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_368, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_368).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_368).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >,
                    &mut ((*v).begin())
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >,
                ) {
                    (__tmp_367, __tmp_371) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_367).bind_lvalue_const(),
                            (__tmp_371).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_366);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_365,) => {
                (*__tmp_365).put(
                    (match (
                        temporary!(__tmp_373, {
                            temporary!(__tmp_374 = (*v).begin());
                            temporary!(__tmp_375 = (*v).end());
                            min_element_88(
                                &raw mut __tmp_373,
                                ParameterObject::bind(&mut __tmp_374),
                                ParameterObject::bind(&mut __tmp_375),
                            )
                        })
                            as *const RandomAccessIterator<
                                CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                            >,
                        temporary!(__tmp_377 = (*v).begin())
                            as *const RandomAccessIterator<
                                CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                            >,
                    ) {
                        (__tmp_372, __tmp_376) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_372).bind_lvalue_const(),
                                (__tmp_376).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64,
                );
            }
        }
    };
    match (match (match ({
        let mut __tmp_381 = {
            is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_381);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_380,) => {
            (*__tmp_380).put(Cpp17EqualityComparable::is_equal(
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            ));
            &raw mut (*__tmp_380)
        }
    } as *mut Stream,)
    {
        (__tmp_379,) => {
            (*__tmp_379).put(is_gteq(CxxVector::compare_three_way(
                (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                (&mut *(*v).element(2_usize)).bind_lvalue_const(),
            )));
            &raw mut (*__tmp_379)
        }
    } as *mut Stream,)
    {
        (__tmp_378,) => {
            (*__tmp_378).put(Cpp17EqualityComparable::is_equal(
                ({
                    let __a: *const _ = &mut *(*v).element(0_usize);
                    let __b: *const _ = &mut *(*v).element(1_usize);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
                .bind_lvalue_const(),
                (&mut *(*v).element(0_usize)).bind_lvalue_const(),
            ));
        }
    };
    {
        temporary!(__tmp_382: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_383: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_382 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_383 = (*v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>;
                let __b = __at(__y) as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_386: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_387: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_385: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_384: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_388: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_384,
                Constructor::construct(
                    &raw mut __tmp_384,
                    ((temporary!(__tmp_385, {
                        let __it = (temporary!(__tmp_386 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_387 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct(&raw mut __tmp_385, (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(&raw mut __tmp_385, (__it.bind_lvalue_const(),));
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_385).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_385).bind_lvalue(),
                                    );
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            (&raw mut __tmp_385).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_385).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_388,
                Constructor::construct(
                    &raw mut __tmp_388,
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_391: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_392: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put(((*v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_390,) => {
                    (*__tmp_390).put({
                        temporary!(__tmp_391 = (*v).begin());
                        temporary!(__tmp_392 = (*v).end());
                        binary_search_89(
                            ParameterObject::bind(&mut __tmp_391),
                            ParameterObject::bind(&mut __tmp_392),
                            LvalueRef::bind(&x),
                        )
                    });
                    &raw mut (*__tmp_390)
                }
            } as *mut Stream,)
            {
                (__tmp_389,) => {
                    (*__tmp_389).put(Cpp17EqualityComparable::is_equal(
                        ({
                            let __a: *const _ = &mut *(*v).element(0_usize);
                            let __b: *const _ = &mut *(*v).element(1_usize);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                        .bind_lvalue_const(),
                        (&mut *(*v).element(1_usize)).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_394: [ CxxVector<i32> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_393: CxxVector<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_393,
                Constructor::construct(
                    &raw mut __tmp_393,
                    ((&mut (CxxInitializerList::new(
                        temporary!(__tmp_394, {
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_394)[0],
                                (
                                    (&mut (CxxInitializerList::new(
                                        &mut ([3, 1]) as *const i32,
                                        2,
                                    )))
                                        .bind_parameter_object(),
                                ),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_394)[1],
                                (
                                    (&mut (CxxInitializerList::new(&mut ([2]) as *const i32, 1)))
                                        .bind_parameter_object(),
                                ),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_394)[2],
                                (
                                    (&mut (CxxInitializerList::new(
                                        &mut ([3, 1]) as *const i32,
                                        2,
                                    )))
                                        .bind_parameter_object(),
                                ),
                            );
                            Constructor::construct(&raw mut (*&raw mut __tmp_394)[3], ());
                        }) as *const CxxVector<i32>,
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_50(ParameterObject::bind(&mut __tmp_393))
        }
    };
    {
        temporary!(__tmp_397: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_398: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_399: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_400: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_396: [ CxxVector<Vec<libc::c_char>> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_395: CxxVector<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_395,
                Constructor::construct(
                    &raw mut __tmp_395,
                    ((&mut (CxxInitializerList::new(
                        temporary!(__tmp_396, {
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_396)[0],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_397 = [std::slice::from_raw_parts(
                                            c"b".as_ptr(),
                                            (0..)
                                                .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec(),]
                                    )
                                        as *const Vec<libc::c_char>,
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_396)[1],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_398 = [
                                            std::slice::from_raw_parts(
                                                c"a".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                c"c".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                        ]
                                    )
                                        as *const Vec<libc::c_char>,
                                    2,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_396)[2],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_399 = [std::slice::from_raw_parts(
                                            c"b".as_ptr(),
                                            (0..)
                                                .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec(),]
                                    )
                                        as *const Vec<libc::c_char>,
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_396)[3],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_400 = [std::slice::from_raw_parts(
                                            c"a".as_ptr(),
                                            (0..)
                                                .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec(),]
                                    )
                                        as *const Vec<libc::c_char>,
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                        }) as *const CxxVector<Vec<libc::c_char>>,
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_54(ParameterObject::bind(&mut __tmp_395))
        }
    };
    {
        temporary!(__tmp_402: [ (Vec<libc::c_char>, i32) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_401: CxxVector<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_401,
                Constructor::construct(
                    &raw mut __tmp_401,
                    ((&mut (CxxInitializerList::new(
                        temporary!(
                            __tmp_402 = [
                                (
                                    std::slice::from_raw_parts(
                                        c"b".as_ptr(),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    1
                                ),
                                (
                                    std::slice::from_raw_parts(
                                        c"a".as_ptr(),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    9
                                ),
                                (
                                    std::slice::from_raw_parts(
                                        c"b".as_ptr(),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    1
                                ),
                                (
                                    std::slice::from_raw_parts(
                                        c"a".as_ptr(),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    2
                                ),
                            ]
                        ) as *const (Vec<libc::c_char>, i32),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_58(ParameterObject::bind(&mut __tmp_401))
        }
    };
    {
        temporary!(__tmp_404: [ (i32, Vec<libc::c_char>) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_403: CxxVector<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_403,
                Constructor::construct(
                    &raw mut __tmp_403,
                    ((&mut (CxxInitializerList::new(
                        temporary!(
                            __tmp_404 = [
                                (
                                    2,
                                    std::slice::from_raw_parts(
                                        c"x".as_ptr(),
                                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                ),
                                (
                                    1,
                                    std::slice::from_raw_parts(
                                        c"z".as_ptr(),
                                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                ),
                                (
                                    2,
                                    std::slice::from_raw_parts(
                                        c"x".as_ptr(),
                                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                ),
                                (
                                    1,
                                    std::slice::from_raw_parts(
                                        c"y".as_ptr(),
                                        (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                ),
                            ]
                        ) as *const (i32, Vec<libc::c_char>),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_62(ParameterObject::bind(&mut __tmp_403))
        }
    };
    {
        temporary!(__tmp_406: [ [Vec<libc::c_char>; 2] ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_405: CxxVector<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_405,
                Constructor::construct(
                    &raw mut __tmp_405,
                    ((&mut (CxxInitializerList::new(
                        temporary!(
                            __tmp_406 = [
                                [
                                    std::slice::from_raw_parts(
                                        c"b".as_ptr(),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        c"a".as_ptr(),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ],
                                [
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
                                ],
                                [
                                    std::slice::from_raw_parts(
                                        c"b".as_ptr(),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        c"a".as_ptr(),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ],
                                [
                                    std::slice::from_raw_parts(
                                        c"".as_ptr(),
                                        (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        c"z".as_ptr(),
                                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ],
                            ]
                        ) as *const [Vec<libc::c_char>; 2],
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_66(ParameterObject::bind(&mut __tmp_405))
        }
    };
    {
        temporary!(__tmp_407: CxxVector<[i32; 2]> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_407,
                Constructor::construct(
                    &raw mut __tmp_407,
                    ((&mut (CxxInitializerList::new(
                        &mut ([[2, 1,], [1, 2,], [2, 1,], [0, 5,],]) as *const [i32; 2],
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_70(ParameterObject::bind(&mut __tmp_407))
        }
    };
    {
        temporary!(__tmp_410: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_411: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_412: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_413: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_409: [ std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_408: CxxVector<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_408, Constructor::construct( &raw mut __tmp_408 , ((& mut (CxxInitializerList::new(  temporary!(__tmp_409, { std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_409)[0], & std::mem::transmute(*b"b\0") , RvalueRef::bind(temporary!(__tmp_410 = 1 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_409)[1], & std::mem::transmute(*b"a\0") , RvalueRef::bind(temporary!(__tmp_411 = 9 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_409)[2], & std::mem::transmute(*b"b\0") , RvalueRef::bind(temporary!(__tmp_412 = 1 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_409)[3], & std::mem::transmute(*b"a\0") , RvalueRef::bind(temporary!(__tmp_413 = 2 ) )) ;
} )  as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_   , 4) )).bind_parameter_object(),)) );
            run_74(ParameterObject::bind(&mut __tmp_408))
        }
    };
    {
        temporary!(__tmp_417: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_416: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_418: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_420: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_419: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_421: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_423: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_422: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_424: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_426: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_425: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_427: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_415: [ std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_414: CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_414, Constructor::construct( &raw mut __tmp_414 , ((& mut (CxxInitializerList::new(  temporary!(__tmp_415, { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_415)[0], ParameterObject::bind(temporary!(__tmp_416 = CxxInitializerList::new(  temporary!(__tmp_417 = [ std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 1) )) , LvalueRef::bind(temporary!(__tmp_418 = CxxAllocator::zero_init() ) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_415)[1], ParameterObject::bind(temporary!(__tmp_419 = CxxInitializerList::new(  temporary!(__tmp_420 = [ std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"c" .as_ptr()  , (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 2) )) , LvalueRef::bind(temporary!(__tmp_421 = CxxAllocator::zero_init() ) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_415)[2], ParameterObject::bind(temporary!(__tmp_422 = CxxInitializerList::new(  temporary!(__tmp_423 = [ std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 1) )) , LvalueRef::bind(temporary!(__tmp_424 = CxxAllocator::zero_init() ) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_415)[3], ParameterObject::bind(temporary!(__tmp_425 = CxxInitializerList::new(  temporary!(__tmp_426 = [ std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 1) )) , LvalueRef::bind(temporary!(__tmp_427 = CxxAllocator::zero_init() ) )) ;
} )  as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____   , 4) )).bind_parameter_object(),)) );
            run_78(ParameterObject::bind(&mut __tmp_414))
        }
    };
    {
        temporary!(__tmp_431: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_430: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_432: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_434: [ i32 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_433: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_435: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_437: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_436: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_438: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_429: [ std_list_int__std_allocator_int__ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_428: CxxVector<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_428,
                Constructor::construct(
                    &raw mut __tmp_428,
                    ((&mut (CxxInitializerList::new(
                        temporary!(__tmp_429, {
                            std_list_int__std_allocator_int__::constructor_6(
                                &raw mut (*&raw mut __tmp_429)[0],
                                ParameterObject::bind(temporary!(
                                    __tmp_430 = CxxInitializerList::new(
                                        temporary!(__tmp_431 = [3, 1,]) as *const i32,
                                        2
                                    )
                                )),
                                LvalueRef::bind(temporary!(__tmp_432 = CxxAllocator::zero_init())),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                &raw mut (*&raw mut __tmp_429)[1],
                                ParameterObject::bind(temporary!(
                                    __tmp_433 = CxxInitializerList::new(
                                        temporary!(__tmp_434 = [2,]) as *const i32,
                                        1
                                    )
                                )),
                                LvalueRef::bind(temporary!(__tmp_435 = CxxAllocator::zero_init())),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                &raw mut (*&raw mut __tmp_429)[2],
                                ParameterObject::bind(temporary!(
                                    __tmp_436 = CxxInitializerList::new(
                                        temporary!(__tmp_437 = [3, 1,]) as *const i32,
                                        2
                                    )
                                )),
                                LvalueRef::bind(temporary!(__tmp_438 = CxxAllocator::zero_init())),
                            );
                            std_list_int__std_allocator_int__::constructor_1(
                                &raw mut (*&raw mut __tmp_429)[3],
                            );
                        }) as *const std_list_int__std_allocator_int__,
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_82(ParameterObject::bind(&mut __tmp_428))
        }
    };
    {
        temporary!(__tmp_441: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_442: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_443: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_440: [ CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_439: CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_439,
                Constructor::construct(
                    &raw mut __tmp_439,
                    ((&mut (CxxInitializerList::new(
                        temporary!(__tmp_440, {
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_440)[0],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_441 = [(
                                            std::slice::from_raw_parts(
                                                c"b".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                c"c".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        ),]
                                    )
                                        as *const (Vec<libc::c_char>, Vec<libc::c_char>),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_440)[1],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_442 = [(
                                            std::slice::from_raw_parts(
                                                c"a".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                c"c".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        ),]
                                    )
                                        as *const (Vec<libc::c_char>, Vec<libc::c_char>),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                &raw mut (*&raw mut __tmp_440)[2],
                                ((&mut (CxxInitializerList::new(
                                    temporary!(
                                        __tmp_443 = [(
                                            std::slice::from_raw_parts(
                                                c"b".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                c"c".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        ),]
                                    )
                                        as *const (Vec<libc::c_char>, Vec<libc::c_char>),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(&raw mut (*&raw mut __tmp_440)[3], ());
                        })
                            as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_86(ParameterObject::bind(&mut __tmp_439))
        }
    };
    0
}
pub unsafe fn advance_by_90(
    it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_91(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_92(
    it: LvalueRef<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_93(
    it: LvalueRef<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_94(
    it: LvalueRef<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_95(
    it: LvalueRef<RandomAccessIterator<[i32; 2]>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_96(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_97(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it =  it.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_98(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_99(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it =
        it.as_ptr() as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_100(it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    advance_by_90(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_101(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut n: i64,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    advance_by_91(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_102(
    it: LvalueRef<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut n: i64,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    advance_by_92(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_103(
    it: LvalueRef<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut n: i64,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    advance_by_93(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_104(it: LvalueRef<RandomAccessIterator<[Vec<libc::c_char>; 2]>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    advance_by_94(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_105(it: LvalueRef<RandomAccessIterator<[i32; 2]>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    advance_by_95(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_106(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
) {
    let it = it.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    advance_by_96(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_107(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
) {
    let it =  it.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    advance_by_97(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_108(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    advance_by_98(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_109(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut n: i64,
) {
    let it =
        it.as_ptr() as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    advance_by_99(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_110(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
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
pub unsafe fn distance_between_111(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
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
pub unsafe fn distance_between_112(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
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
pub unsafe fn distance_between_113(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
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
pub unsafe fn distance_between_114(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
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
pub unsafe fn distance_between_115(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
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
pub unsafe fn distance_between_116(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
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
pub unsafe fn distance_between_117(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first =  first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let last =  last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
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
pub unsafe fn distance_between_118(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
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
pub unsafe fn distance_between_119(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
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
pub unsafe fn distance_120(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    {
        temporary!(__tmp_444: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_445: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_444,
                Constructor::construct(&raw mut __tmp_444, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_445,
                Constructor::construct(&raw mut __tmp_445, ((last).bind_lvalue_const(),))
            );
            distance_between_110(
                ParameterObject::bind(&mut __tmp_444),
                ParameterObject::bind(&mut __tmp_445),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_121(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    {
        temporary!(__tmp_446: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_447: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_446,
                Constructor::construct(&raw mut __tmp_446, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_447,
                Constructor::construct(&raw mut __tmp_447, ((last).bind_lvalue_const(),))
            );
            distance_between_111(
                ParameterObject::bind(&mut __tmp_446),
                ParameterObject::bind(&mut __tmp_447),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_122(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    {
        temporary!(__tmp_448: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_449: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_448,
                Constructor::construct(&raw mut __tmp_448, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_449,
                Constructor::construct(&raw mut __tmp_449, ((last).bind_lvalue_const(),))
            );
            distance_between_112(
                ParameterObject::bind(&mut __tmp_448),
                ParameterObject::bind(&mut __tmp_449),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_123(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    {
        temporary!(__tmp_450: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_451: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_450,
                Constructor::construct(&raw mut __tmp_450, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_451,
                Constructor::construct(&raw mut __tmp_451, ((last).bind_lvalue_const(),))
            );
            distance_between_113(
                ParameterObject::bind(&mut __tmp_450),
                ParameterObject::bind(&mut __tmp_451),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_124(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    {
        temporary!(__tmp_452: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_453: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_452,
                Constructor::construct(&raw mut __tmp_452, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_453,
                Constructor::construct(&raw mut __tmp_453, ((last).bind_lvalue_const(),))
            );
            distance_between_114(
                ParameterObject::bind(&mut __tmp_452),
                ParameterObject::bind(&mut __tmp_453),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_125(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    {
        temporary!(__tmp_454: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_455: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_454,
                Constructor::construct(&raw mut __tmp_454, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_455,
                Constructor::construct(&raw mut __tmp_455, ((last).bind_lvalue_const(),))
            );
            distance_between_115(
                ParameterObject::bind(&mut __tmp_454),
                ParameterObject::bind(&mut __tmp_455),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_126(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) -> isize {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    {
        temporary!(__tmp_456: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_457: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_456,
                Constructor::construct(&raw mut __tmp_456, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_457,
                Constructor::construct(&raw mut __tmp_457, ((last).bind_lvalue_const(),))
            );
            distance_between_116(
                ParameterObject::bind(&mut __tmp_456),
                ParameterObject::bind(&mut __tmp_457),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_127(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) -> isize {
    let first =  first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let last =  last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    {
        temporary!(__tmp_458: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_459: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_458,
                Constructor::construct(&raw mut __tmp_458, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_459,
                Constructor::construct(&raw mut __tmp_459, ((last).bind_lvalue_const(),))
            );
            distance_between_117(
                ParameterObject::bind(&mut __tmp_458),
                ParameterObject::bind(&mut __tmp_459),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_128(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    {
        temporary!(__tmp_460: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_461: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_460,
                Constructor::construct(&raw mut __tmp_460, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_461,
                Constructor::construct(&raw mut __tmp_461, ((last).bind_lvalue_const(),))
            );
            distance_between_118(
                ParameterObject::bind(&mut __tmp_460),
                ParameterObject::bind(&mut __tmp_461),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_129(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> isize {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    {
        temporary!(__tmp_462: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_463: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_462,
                Constructor::construct(&raw mut __tmp_462, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_463,
                Constructor::construct(&raw mut __tmp_463, ((last).bind_lvalue_const(),))
            );
            distance_between_119(
                ParameterObject::bind(&mut __tmp_462),
                ParameterObject::bind(&mut __tmp_463),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn count_51(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let value = value.as_ptr() as *const CxxVector<i32>;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_55(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let value = value.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_59(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut (Vec<libc::c_char>, i32))
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_63(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let value = value.as_ptr() as *const (i32, Vec<libc::c_char>);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut (i32, Vec<libc::c_char>))
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_67(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let value = value.as_ptr() as *const [Vec<libc::c_char>; 2];
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut [Vec<libc::c_char>; 2])
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_71(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let value = value.as_ptr() as *const [i32; 2];
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut [i32; 2])
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_75(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> isize {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let value =  value.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(value))
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_79(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let first =  first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let last =  last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let value =  value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                operator_eq_45(LvalueRef::bind(_a), LvalueRef::bind(value))
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_83(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let value = value.as_ptr() as *const std_list_int__std_allocator_int__;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                let _a: *const std_list_int__std_allocator_int__ =
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__));
                operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(value))
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_87(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    value: LvalueRef<Const<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> isize {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let value = value.as_ptr() as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>)
                    .bind_lvalue_const(),
                (value).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn lower_bound_130(
    __return: *mut RandomAccessIterator<CxxVector<i32>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let value = value.as_ptr() as *const CxxVector<i32>;
    let mut n: isize = {
        temporary!(__tmp_464: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_465: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_464,
                Constructor::construct(&raw mut __tmp_464, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_465,
                Constructor::construct(&raw mut __tmp_465, ((last).bind_lvalue_const(),))
            );
            distance_120(
                ParameterObject::bind(&mut __tmp_464),
                ParameterObject::bind(&mut __tmp_465),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(middle, RandomAccessIterator<CxxVector<i32>>, |middle| {
            Constructor::construct(middle, ((first).bind_lvalue_const(),))
        });
        advance_100(LvalueRef::bind(&mut middle), half as i64);
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_131(
    __return: *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let value = value.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    let mut n: isize = {
        temporary!(__tmp_466: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_467: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_466,
                Constructor::construct(&raw mut __tmp_466, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_467,
                Constructor::construct(&raw mut __tmp_467, ((last).bind_lvalue_const(),))
            );
            distance_121(
                ParameterObject::bind(&mut __tmp_466),
                ParameterObject::bind(&mut __tmp_467),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_101(LvalueRef::bind(&mut middle), half as i64);
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_132(
    __return: *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>,
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
    let mut n: isize = {
        temporary!(__tmp_468: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_469: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_468,
                Constructor::construct(&raw mut __tmp_468, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_469,
                Constructor::construct(&raw mut __tmp_469, ((last).bind_lvalue_const(),))
            );
            distance_122(
                ParameterObject::bind(&mut __tmp_468),
                ParameterObject::bind(&mut __tmp_469),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<(Vec<libc::c_char>, i32)>,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_102(LvalueRef::bind(&mut middle), half as i64);
        if LessThanComparable::is_less(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut (Vec<libc::c_char>, i32))
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_133(
    __return: *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>,
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let value = value.as_ptr() as *const (i32, Vec<libc::c_char>);
    let mut n: isize = {
        temporary!(__tmp_470: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_471: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_470,
                Constructor::construct(&raw mut __tmp_470, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_471,
                Constructor::construct(&raw mut __tmp_471, ((last).bind_lvalue_const(),))
            );
            distance_123(
                ParameterObject::bind(&mut __tmp_470),
                ParameterObject::bind(&mut __tmp_471),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<(i32, Vec<libc::c_char>)>,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_103(LvalueRef::bind(&mut middle), half as i64);
        if LessThanComparable::is_less(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut (i32, Vec<libc::c_char>))
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_134(
    __return: *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>,
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let value = value.as_ptr() as *const [Vec<libc::c_char>; 2];
    let mut n: isize = {
        temporary!(__tmp_472: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_473: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_472,
                Constructor::construct(&raw mut __tmp_472, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_473,
                Constructor::construct(&raw mut __tmp_473, ((last).bind_lvalue_const(),))
            );
            distance_124(
                ParameterObject::bind(&mut __tmp_472),
                ParameterObject::bind(&mut __tmp_473),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<[Vec<libc::c_char>; 2]>,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_104(LvalueRef::bind(&mut middle), half as i64);
        if is_lt(array_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut [Vec<libc::c_char>; 2])
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_135(
    __return: *mut RandomAccessIterator<[i32; 2]>,
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let value = value.as_ptr() as *const [i32; 2];
    let mut n: isize = {
        temporary!(__tmp_474: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_475: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_474,
                Constructor::construct(&raw mut __tmp_474, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_475,
                Constructor::construct(&raw mut __tmp_475, ((last).bind_lvalue_const(),))
            );
            distance_125(
                ParameterObject::bind(&mut __tmp_474),
                ParameterObject::bind(&mut __tmp_475),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(middle, RandomAccessIterator<[i32; 2]>, |middle| {
            Constructor::construct(middle, ((first).bind_lvalue_const(),))
        });
        advance_105(LvalueRef::bind(&mut middle), half as i64);
        if is_lt(array_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut [i32; 2])
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_136(
    __return: *mut RandomAccessIterator<
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
    >,
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let value =  value.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    let mut n: isize = {
        temporary!(__tmp_476: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_477: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_476,
                Constructor::construct(&raw mut __tmp_476, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_477,
                Constructor::construct(&raw mut __tmp_477, ((last).bind_lvalue_const(),))
            );
            distance_126(
                ParameterObject::bind(&mut __tmp_476),
                ParameterObject::bind(&mut __tmp_477),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_106(LvalueRef::bind(&mut middle), half as i64);
        if libcc2rs::is_lt({
            let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
            operator_cmp_17(LvalueRef::bind(_a), LvalueRef::bind(value))
        }) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_137(
    __return: *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let first =  first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let last =  last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let value =  value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let mut n: isize = {
        temporary!(__tmp_478: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_479: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_478,
                Constructor::construct(&raw mut __tmp_478, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_479,
                Constructor::construct(&raw mut __tmp_479, ((last).bind_lvalue_const(),))
            );
            distance_127(
                ParameterObject::bind(&mut __tmp_478),
                ParameterObject::bind(&mut __tmp_479),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(middle,  RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  , |middle| Constructor::construct( middle , ((first ).bind_lvalue_const(),)) );
        advance_107(LvalueRef::bind(&mut middle), half as i64);
        if libcc2rs::is_lt({
            let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
            operator_cmp_46(LvalueRef::bind(_a), LvalueRef::bind(value))
        }) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_138(
    __return: *mut RandomAccessIterator<std_list_int__std_allocator_int__>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let value = value.as_ptr() as *const std_list_int__std_allocator_int__;
    let mut n: isize = {
        temporary!(__tmp_480: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_481: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_480,
                Constructor::construct(&raw mut __tmp_480, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_481,
                Constructor::construct(&raw mut __tmp_481, ((last).bind_lvalue_const(),))
            );
            distance_128(
                ParameterObject::bind(&mut __tmp_480),
                ParameterObject::bind(&mut __tmp_481),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<std_list_int__std_allocator_int__>,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_108(LvalueRef::bind(&mut middle), half as i64);
        if libcc2rs::is_lt({
            let _a: *const std_list_int__std_allocator_int__ =
                &(*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                    as *mut std_list_int__std_allocator_int__));
            operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(value))
        }) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_139(
    __return: *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    value: LvalueRef<Const<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let value = value.as_ptr() as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let mut n: isize = {
        temporary!(__tmp_482: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_483: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_482,
                Constructor::construct(&raw mut __tmp_482, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_483,
                Constructor::construct(&raw mut __tmp_483, ((last).bind_lvalue_const(),))
            );
            distance_129(
                ParameterObject::bind(&mut __tmp_482),
                ParameterObject::bind(&mut __tmp_483),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(
            middle,
            RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
            |middle| Constructor::construct(middle, ((first).bind_lvalue_const(),))
        );
        advance_109(LvalueRef::bind(&mut middle), half as i64);
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>)
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn binary_search_53(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let value = value.as_ptr() as *const CxxVector<i32>;
    object!(it, RandomAccessIterator<CxxVector<i32>>, |it| {
        temporary!(__tmp_484: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_485: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_484,
                Constructor::construct(&raw mut __tmp_484, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_485,
                Constructor::construct(&raw mut __tmp_485, ((last).bind_lvalue_const(),))
            );
            lower_bound_130(
                it,
                ParameterObject::bind(&mut __tmp_484),
                ParameterObject::bind(&mut __tmp_485),
                LvalueRef::bind(value),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut CxxVector<i32>)
            .bind_lvalue_const(),
    ))));
}
pub unsafe fn binary_search_57(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let value = value.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    object!(
        it,
        RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
        |it| {
            temporary!(__tmp_486: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
            temporary!(__tmp_487: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_486,
                    Constructor::construct(&raw mut __tmp_486, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_487,
                    Constructor::construct(&raw mut __tmp_487, ((last).bind_lvalue_const(),))
                );
                lower_bound_131(
                    it,
                    ParameterObject::bind(&mut __tmp_486),
                    ParameterObject::bind(&mut __tmp_487),
                    LvalueRef::bind(value),
                )
            }
        }
    );
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
            as *mut CxxVector<Vec<libc::c_char>>)
            .bind_lvalue_const(),
    ))));
}
pub unsafe fn binary_search_61(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
    object!(it, RandomAccessIterator<(Vec<libc::c_char>, i32)>, |it| {
        temporary!(__tmp_488: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_489: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_488,
                Constructor::construct(&raw mut __tmp_488, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_489,
                Constructor::construct(&raw mut __tmp_489, ((last).bind_lvalue_const(),))
            );
            lower_bound_132(
                it,
                ParameterObject::bind(&mut __tmp_488),
                ParameterObject::bind(&mut __tmp_489),
                LvalueRef::bind(value),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(LessThanComparable::is_less(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
            as *mut (Vec<libc::c_char>, i32))
            .bind_lvalue_const(),
    )));
}
pub unsafe fn binary_search_65(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let value = value.as_ptr() as *const (i32, Vec<libc::c_char>);
    object!(it, RandomAccessIterator<(i32, Vec<libc::c_char>)>, |it| {
        temporary!(__tmp_490: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_491: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_490,
                Constructor::construct(&raw mut __tmp_490, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_491,
                Constructor::construct(&raw mut __tmp_491, ((last).bind_lvalue_const(),))
            );
            lower_bound_133(
                it,
                ParameterObject::bind(&mut __tmp_490),
                ParameterObject::bind(&mut __tmp_491),
                LvalueRef::bind(value),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(LessThanComparable::is_less(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
            as *mut (i32, Vec<libc::c_char>))
            .bind_lvalue_const(),
    )));
}
pub unsafe fn binary_search_69(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let value = value.as_ptr() as *const [Vec<libc::c_char>; 2];
    object!(it, RandomAccessIterator<[Vec<libc::c_char>; 2]>, |it| {
        temporary!(__tmp_492: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_493: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_492,
                Constructor::construct(&raw mut __tmp_492, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_493,
                Constructor::construct(&raw mut __tmp_493, ((last).bind_lvalue_const(),))
            );
            lower_bound_134(
                it,
                ParameterObject::bind(&mut __tmp_492),
                ParameterObject::bind(&mut __tmp_493),
                LvalueRef::bind(value),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(is_lt(array_three_way(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
            as *mut [Vec<libc::c_char>; 2])
            .bind_lvalue_const(),
    ))));
}
pub unsafe fn binary_search_73(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let value = value.as_ptr() as *const [i32; 2];
    object!(it, RandomAccessIterator<[i32; 2]>, |it| {
        temporary!(__tmp_494: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_495: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_494,
                Constructor::construct(&raw mut __tmp_494, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_495,
                Constructor::construct(&raw mut __tmp_495, ((last).bind_lvalue_const(),))
            );
            lower_bound_135(
                it,
                ParameterObject::bind(&mut __tmp_494),
                ParameterObject::bind(&mut __tmp_495),
                LvalueRef::bind(value),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(is_lt(array_three_way(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut [i32; 2])
            .bind_lvalue_const(),
    ))));
}
pub unsafe fn binary_search_77(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let value =  value.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  ;
    object!(
        it,
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        |it| {
            temporary!(__tmp_496: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
            temporary!(__tmp_497: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_496,
                    Constructor::construct(&raw mut __tmp_496, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_497,
                    Constructor::construct(&raw mut __tmp_497, ((last).bind_lvalue_const(),))
                );
                lower_bound_136(
                    it,
                    ParameterObject::bind(&mut __tmp_496),
                    ParameterObject::bind(&mut __tmp_497),
                    LvalueRef::bind(value),
                )
            }
        }
    );
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt({
        let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = value ;
        operator_cmp_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ) , )
    })));
}
pub unsafe fn binary_search_81(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let first =  first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let last =  last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let value =  value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    object!(it,  RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  , |it| { temporary!(__tmp_498: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());temporary!(__tmp_499: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());  { temporary!(__tmp_498, Constructor::construct( &raw mut __tmp_498 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_499, Constructor::construct( &raw mut __tmp_499 , ((last ).bind_lvalue_const(),)) ); lower_bound_137 ( it , ParameterObject::bind(& mut __tmp_498) , ParameterObject::bind(& mut __tmp_499) , LvalueRef ::bind ( value ) , ) }    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt({
        let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = value ;
        operator_cmp_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ) , )
    })));
}
pub unsafe fn binary_search_85(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let value = value.as_ptr() as *const std_list_int__std_allocator_int__;
    object!(
        it,
        RandomAccessIterator<std_list_int__std_allocator_int__>,
        |it| {
            temporary!(__tmp_500: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
            temporary!(__tmp_501: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_500,
                    Constructor::construct(&raw mut __tmp_500, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_501,
                    Constructor::construct(&raw mut __tmp_501, ((last).bind_lvalue_const(),))
                );
                lower_bound_138(
                    it,
                    ParameterObject::bind(&mut __tmp_500),
                    ParameterObject::bind(&mut __tmp_501),
                    LvalueRef::bind(value),
                )
            }
        }
    );
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt({
        let _a: *const std_list_int__std_allocator_int__ = value;
        operator_cmp_49(
            LvalueRef::bind(_a),
            LvalueRef::bind(
                &(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut std_list_int__std_allocator_int__)),
            ),
        )
    })));
}
pub unsafe fn binary_search_89(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    value: LvalueRef<Const<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> bool {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let value = value.as_ptr() as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    object!(
        it,
        RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
        |it| {
            temporary!(__tmp_502: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
            temporary!(__tmp_503: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_502,
                    Constructor::construct(&raw mut __tmp_502, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_503,
                    Constructor::construct(&raw mut __tmp_503, ((last).bind_lvalue_const(),))
                );
                lower_bound_139(
                    it,
                    ParameterObject::bind(&mut __tmp_502),
                    ParameterObject::bind(&mut __tmp_503),
                    LvalueRef::bind(value),
                )
            }
        }
    );
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        (value).bind_lvalue_const(),
        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
            as *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>)
            .bind_lvalue_const(),
    ))));
}
pub unsafe fn min_element_52(
    __return: *mut RandomAccessIterator<CxxVector<i32>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<CxxVector<i32>>, |result| {
        Constructor::construct(result, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_56(
    __return: *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_60(
    __return: *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>,
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<(Vec<libc::c_char>, i32)>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if LessThanComparable::is_less(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut (Vec<libc::c_char>, i32))
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut (Vec<libc::c_char>, i32))
                    .bind_lvalue_const(),
            ) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_64(
    __return: *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>,
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<(i32, Vec<libc::c_char>)>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if LessThanComparable::is_less(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut (i32, Vec<libc::c_char>))
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut (i32, Vec<libc::c_char>))
                    .bind_lvalue_const(),
            ) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_68(
    __return: *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>,
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<[Vec<libc::c_char>; 2]>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(array_three_way(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut [Vec<libc::c_char>; 2])
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut [Vec<libc::c_char>; 2])
                    .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_72(
    __return: *mut RandomAccessIterator<[i32; 2]>,
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    let last = last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<[i32; 2]>, |result| {
        Constructor::construct(result, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(array_three_way(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut [i32; 2])
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut [i32; 2])
                    .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_76(
    __return: *mut RandomAccessIterator<
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
    >,
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt({
                let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((& mut result ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                operator_cmp_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_80(
    __return: *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let first =  first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    let last =  last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  ;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result,  RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  , |result| Constructor::construct( result , ((first ).bind_lvalue_const(),)) );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt({
                let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((& mut result ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                operator_cmp_46(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_84(
    __return: *mut RandomAccessIterator<std_list_int__std_allocator_int__>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<std_list_int__std_allocator_int__>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt({
                let _a: *const std_list_int__std_allocator_int__ =
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__));
                let _b: *const std_list_int__std_allocator_int__ =
                    &(*((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__));
                operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_88(
    __return: *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>)
                    .bind_lvalue_const(),
                ((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>)
                    .bind_lvalue_const(),
            )) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn pair_compare_140(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn pair_operator_Spaceship_141(
    a: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    b: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>);
    let b = b.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>);
    let mut order: libcc2rs::StrongOrdering = {
        let _a: *const Vec<libc::c_char> = &(*a).0;
        let _b: *const Vec<libc::c_char> = &(*b).0;
        pair_compare_140(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
    return if !(libcc2rs::is_eq(order)) {
        order
    } else {
        {
            let _a: *const Vec<libc::c_char> = &(*a).1;
            let _b: *const Vec<libc::c_char> = &(*b).1;
            pair_compare_140(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }
    };
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *mut Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_17(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_17(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *mut Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *mut Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl LessThanComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; let b =  b.as_ptr() as *mut Self  ; __return .write ( libcc2rs::is_lt(   { let _a: *const Self  = a ; operator_cmp_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }    ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write ( libcc2rs::is_lt(   { let _a: *const Self  = a ; operator_cmp_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }    ) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; let b =  b.as_ptr() as *mut Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *mut Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *mut Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(__return, LvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_list_int__std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_list_int__std_allocator_int__::constructor_7(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_5(__return, RvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_list_int__std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_list_int__std_allocator_int__::constructor_9(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::copy_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_1);
}
