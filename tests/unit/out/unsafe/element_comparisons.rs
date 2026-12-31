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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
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
    type DifferenceType = isize;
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
    type DifferenceType = isize;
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
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: *const [ libc::c_char ; 2] , rest: RvalueRef<i32 >, ) { let rest = (rest.as_ptr() as *mut i32 ); std___cpp2rust_tuple_elements_1__int_::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write({ let mut __tmp_0 = { ( * first ) .as_ptr()  }; std::slice::from_raw_parts((__tmp_0 ), (0..).take_while(|&i| *(__tmp_0 ).add(i) != 0).count() + 1).to_vec() } ); } }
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
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) -> *mut std___cpp2rust_tuple_elements_1__int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_1__int_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__int_ ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) } }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).element).write(std::mem::replace((&mut ( * _a0 ) . element ), vec![0]) ); } }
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
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
pub static mut value_0: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&(*elements).element);
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: *const [libc::c_char; 2],
        values_1: RvalueRef<i32>,
    ) {
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , values_0 , RvalueRef::bind(values_1 )) ;
    }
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
        let _a0 = (_a0.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__swap_30_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
    }
    unsafe fn __assign_28_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        {
            match (
                (((__cpp2rust_element_1(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((__cpp2rust_element_3(LvalueRef::bind(&(*other).__elements))).as_ptr()
                    as *const Vec<libc::c_char>) as *const Vec<libc::c_char>),
            ) {
                (__tmp_1, __tmp_2) => {
                    (*__tmp_1) = ((*__tmp_2).clone());
                }
            };
            (*((__cpp2rust_element_2(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_4(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const i32))
        };
    }
    unsafe fn __assign_moved_29_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        {
            match (
                (((__cpp2rust_element_1(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((__cpp2rust_element_1(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_3, __tmp_4) => {
                    (*__tmp_3) = std::mem::replace((&mut (*__tmp_4)), vec![0]);
                }
            };
            (*((__cpp2rust_element_2(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_2(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32))
        };
    }
    unsafe fn __swap_30_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        {
            swap(
                ((__cpp2rust_element_1(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>)
                    .bind_lvalue(),
                ((__cpp2rust_element_1(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>)
                    .bind_lvalue(),
            );
            swap(
                ((__cpp2rust_element_2(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_2(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
            )
        };
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
        >,
    ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>
    {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_28_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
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
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_moved_29_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_5(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t = (t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(
        ((__cpp2rust_element_3(LvalueRef::bind(&(*t).__elements))).as_ptr()
            as *const Vec<libc::c_char>),
    );
}
pub unsafe fn get_6(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(
        ((__cpp2rust_element_4(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn __cpp2rust_tuple_equal_7(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    {
        return ((&(*((get_5(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
            == (&(*((get_5(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>))))
            && (__cpp2rust_tuple_equal_8(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_8(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    {
        return ((*((get_6(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((get_6(LvalueRef::bind(b))).as_ptr() as *const i32)))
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
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_10(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return __cpp2rust_tuple_equal_7(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_element_order_11(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    let b = (b.as_ptr() as *const Vec<libc::c_char>);
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_element_order_12(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_13(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const Vec<libc::c_char> =
                ((get_5(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>);
            let _b: *const Vec<libc::c_char> =
                ((get_5(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>);
            __cpp2rust_element_order_11(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_14(LvalueRef::bind(a), LvalueRef::bind(b));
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
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = ((get_6(LvalueRef::bind(a))).as_ptr() as *const i32);
            let _b: *const i32 = ((get_6(LvalueRef::bind(b))).as_ptr() as *const i32);
            __cpp2rust_element_order_12(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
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
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    {
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_16(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return __cpp2rust_tuple_order_13(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return (Box::leak(Box::new(std::mem::replace((&mut (*args)), vec![0])))
            as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return (Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *mut i32);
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
pub unsafe fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *const i32);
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
pub unsafe fn __cpp2rust_new_element_21(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_17(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_22(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_18(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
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
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_25(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_27(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_29(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_30(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_31(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_32(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *mut CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_33(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_34(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_35(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let other = (other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_36(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *const CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_37(
    a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    b: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_38(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = (a.as_ptr() as *mut CxxAllocator<i32>);
    let b = (b.as_ptr() as *mut CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_equal_39(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut i : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
    let mut j : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
    'loop_: while {
        temporary!(__tmp_5: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_5 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_6 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }))
    } {
        if ! ( ( (&( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ) ) { return false ;
}
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut i ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut j ) , ) ;
    }
    return {
        temporary!(__tmp_7: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_7 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_8 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        })
    };
}
pub unsafe fn __cpp2rust_equal_41(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_9: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_9 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
        })) && (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_10 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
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
        temporary!(__tmp_11: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_12: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_11 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_12 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_12))
        })
    };
}
pub unsafe fn __cpp2rust_three_way_43(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    let b = (b.as_ptr() as *const Vec<libc::c_char>);
    {
        return StrongOrdering::from((*a).compare_chars((*b).chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_three_way_44(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*a), &(*b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_compare_45(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut i : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
    let mut j : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
    'loop_: while {
        temporary!(__tmp_13: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_13 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_13))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_14 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_14))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const Vec<libc::c_char>  = & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
            let _b: *const Vec<libc::c_char>  = & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
            __cpp2rust_three_way_43(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut i ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut j ) , ) ;
    }
    return if {
        temporary!(__tmp_15: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_15 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_15))
        })
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_16: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
                temporary!(__tmp_16 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
                operator_eq_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_16))
            })
        } {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
}
pub unsafe fn __cpp2rust_compare_46(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_17: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_17 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_17))
        })) && (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_18 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_18))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const i32 = &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const i32));
            let _b: *const i32 = &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const i32));
            __cpp2rust_three_way_44(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return if {
        temporary!(__tmp_19: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_19 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_19))
        })
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_20: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
                temporary!(
                    __tmp_20 = std_list_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*b)
                    ),)
                );
                operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_20))
            })
        } {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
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
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __position_ .prefix_inc() ;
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
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut Vec<libc::c_char> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__position_) == ((*b).__position_));
}
pub unsafe fn operator_eq_47(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__position_) == ((*b).__position_));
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
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>> ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); ( { let _first: *const Vec<libc::c_char>  = (( * values ) ).begin() ; let _last: *const Vec<libc::c_char>  = (( * values ) ).end() ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); __cpp2rust_copied_25 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , ) } ) ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( * this ) . size_ ;
} pub unsafe fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_back ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * this ) . size_ .prefix_dec() ;
( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( { let _a: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _b: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_swap_allocators_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ;
} unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . slots_ ).bind_lvalue(), (& mut ( * other ) . slots_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . first_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . first_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_27 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_21: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_21 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_21 ) , ) } ) ) } { 'for_body: { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( * this ) . size_ ) < ( ( * this ) . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( ( ( * this ) . capacity_ ) == ( 0_usize ) ) { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut Vec<libc::c_char> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut Vec<libc::c_char> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( ( assigned ) < ( ( * this ) . size_ ) ) ) && ( ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) { match ((((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_22, __tmp_23,) => { {( * __tmp_22 ) = ((( * __tmp_23 ) ).clone()) ;
} } } ;
assigned .prefix_inc() ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} 'loop_: while ( ( ( * this ) . size_ ) > ( assigned ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this ) , ) ;
} std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
} unsafe fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_element_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_element_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( first ) != ( last ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} } unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_replaces_allocator_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_35 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_29 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_31 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn operator_eq_48(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    return ( ( ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * a ) ) , ) ) == ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * b ) ) , ) ) ) ) && ( __cpp2rust_equal_39 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_cmp_49(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    return __cpp2rust_compare_45(LvalueRef::bind(a), LvalueRef::bind(b));
}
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
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args));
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
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_list_node_int_) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_list_link) -> *mut std___cpp2rust_list_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_)
    }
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
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_);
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
        let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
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
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_);
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_42(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_50(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    return (((*a).__link_) == ((*b).__link_));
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
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_24: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_24 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this),
                    _position,
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_list_int__std_allocator_int__);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_26(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_25: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_25 =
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
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , _first , _last , )
            })
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).end_ = (Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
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
        let this = (this.as_ptr() as *const std_list_int__std_allocator_int__);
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
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_list_int__std_allocator_int__);
        return (*this).size_;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                std_list_int__std_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link);
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(this), _next, _link)
        });
    }
    pub unsafe fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        ({
            let _node: *mut std___cpp2rust_list_node_int_ =
                std_list_int__std_allocator_int__::__unlink(
                    LvalueRef::bind(this),
                    position.__link_,
                );
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(this), _node)
        });
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_55(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_27: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_26: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_26,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __tmp_26,
                            LvalueRef::bind(temporary!(
                                __tmp_27 = std_list_int__std_allocator_int__::erase_54(
                                    LvalueRef::bind(this),
                                    first,
                                )
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_),
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        swap(
            (&mut (*this).end_).bind_lvalue(),
            (&mut (*other).end_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        ({
            let _a: *mut CxxAllocator<i32> = &mut (*this).allocator_;
            let _b: *mut CxxAllocator<i32> = &mut (*other).allocator_;
            __cpp2rust_swap_allocators_38(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        __cpp2rust_delete_24(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        if ({
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_28(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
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
                temporary!(__tmp_28: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                !({
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_28 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                            &raw mut (*other)
                        ),)
                    );
                    operator_eq_50(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_28))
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
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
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
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_);
    }
    pub unsafe fn assign_15_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_29: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            (!({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_29 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_eq_50(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_29))
            })) && (!({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
                operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&last))
            }))
        } {
            (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)) = (*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32));
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        if ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_30: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_30 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::erase_55(
                        LvalueRef::bind(this),
                        {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&position),
                            );
                            __v
                        },
                        _last,
                    )
                })
            };
        } else {
            {
                temporary!(__tmp_31: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _position: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_31 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , first , last , )
                })
            };
        }
    }
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ((first) != (last)) {
            ({
                let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link);
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this),
                    position.__link_,
                    _link,
                )
            });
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
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            ({
                let _link: *mut std___cpp2rust_list_link = (base_ptr!(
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
                    as *mut std___cpp2rust_list_link);
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this),
                    position.__link_,
                    _link,
                )
            });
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
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_node_19(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_node_20(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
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
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *const std_list_int__std_allocator_int__);
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_34(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_36(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            ({
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::assign_15_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _first , _last , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        if ((this) != (other)) {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if ({
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_30(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_32(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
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
pub unsafe fn operator_eq_51(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    return ((std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*a))))
        == (std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*b)))))
        && (__cpp2rust_equal_41(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_cmp_52(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    return __cpp2rust_compare_46(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn run_53(v: ParameterObject<CxxVector<CxxVector<i32>>>) {
    let v = (v.as_ptr() as *mut CxxVector<CxxVector<i32>>);
    object!(x, (CxxVector<i32>), |x| Constructor::construct(
        (x),
        ((&mut *(*v).element((1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_36: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_33 = {
                ((match (
                    (temporary!(__tmp_35, {
                        let __it = (temporary!(__tmp_36 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_37 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_35), (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<CxxVector<i32>>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<CxxVector<i32>>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_33));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_32,) => {
                (*__tmp_32).put(
                    (({
                        temporary!(__tmp_39 = (*v).begin());
                        temporary!(__tmp_40 = (*v).end());
                        count_54(
                            ParameterObject::bind(&mut __tmp_39),
                            ParameterObject::bind(&mut __tmp_40),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_45: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_53: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_42 = {
                ((match (
                    (temporary!(__tmp_44, {
                        let __it = (temporary!(__tmp_45 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_46 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_44), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_44).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_44).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<CxxVector<i32>>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<CxxVector<i32>>),
                ) {
                    (__tmp_43, __tmp_47) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_43).bind_lvalue_const(),
                            (__tmp_47).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_42));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_41,) => {
                (*__tmp_41).put(
                    ((match (
                        (temporary!(
                            __tmp_49,
                            ({
                                temporary!(__tmp_50 = (*v).begin());
                                temporary!(__tmp_51 = (*v).end());
                                min_element_55(
                                    &raw mut __tmp_49,
                                    ParameterObject::bind(&mut __tmp_50),
                                    ParameterObject::bind(&mut __tmp_51),
                                )
                            })
                        ) as *const RandomAccessIterator<CxxVector<i32>>),
                        (temporary!(__tmp_53 = (*v).begin())
                            as *const RandomAccessIterator<CxxVector<i32>>),
                    ) {
                        (__tmp_48, __tmp_52) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_48).bind_lvalue_const(),
                                (__tmp_52).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_57 = {
            (is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_57));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_56,) => {
            (*__tmp_56).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_56)
        }
    } as *mut Stream),)
    {
        (__tmp_55,) => {
            (*__tmp_55).put(
                (is_gteq(CxxVector::compare_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_55)
        }
    } as *mut Stream),)
    {
        (__tmp_54,) => {
            (*__tmp_54).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_58: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_58 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_59 = (*v).end()))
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
        temporary!(__tmp_62: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_63: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_61: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_60: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_60,
                Constructor::construct(
                    (&raw mut __tmp_60),
                    ((temporary!(__tmp_61, {
                        let __it = (temporary!(__tmp_62 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_63 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_61), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_61),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_61).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_61).bind_lvalue(),
                                    );
                                    <CxxVector<i32> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_61).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_61).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_64,
                Constructor::construct(
                    (&raw mut __tmp_64),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_67: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_66,) => {
                    (*__tmp_66).put(
                        ({
                            temporary!(__tmp_67 = (*v).begin());
                            temporary!(__tmp_68 = (*v).end());
                            binary_search_56(
                                ParameterObject::bind(&mut __tmp_67),
                                ParameterObject::bind(&mut __tmp_68),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_66)
                }
            } as *mut Stream),)
            {
                (__tmp_65,) => {
                    (*__tmp_65).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_57(v: ParameterObject<CxxVector<CxxVector<Vec<libc::c_char>>>>) {
    let v = (v.as_ptr() as *mut CxxVector<CxxVector<Vec<libc::c_char>>>);
    object!(x, (CxxVector<Vec<libc::c_char>>), |x| {
        Constructor::construct((x), ((&mut *(*v).element((1_usize))).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_73: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_77: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_70 = {
                ((match (
                    (temporary!(__tmp_72, {
                        let __it = (temporary!(__tmp_73 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_74 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_72), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_70));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_69,) => {
                (*__tmp_69).put(
                    (({
                        temporary!(__tmp_76 = (*v).begin());
                        temporary!(__tmp_77 = (*v).end());
                        count_58(
                            ParameterObject::bind(&mut __tmp_76),
                            ParameterObject::bind(&mut __tmp_77),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_82: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_83: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_87: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_90: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_79 = {
                ((match (
                    (temporary!(__tmp_81, {
                        let __it = (temporary!(__tmp_82 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_83 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_81), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_81).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_81).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                ) {
                    (__tmp_80, __tmp_84) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_80).bind_lvalue_const(),
                            (__tmp_84).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_79));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_78,) => {
                (*__tmp_78).put(
                    ((match (
                        (temporary!(
                            __tmp_86,
                            ({
                                temporary!(__tmp_87 = (*v).begin());
                                temporary!(__tmp_88 = (*v).end());
                                min_element_59(
                                    &raw mut __tmp_86,
                                    ParameterObject::bind(&mut __tmp_87),
                                    ParameterObject::bind(&mut __tmp_88),
                                )
                            })
                        )
                            as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                        (temporary!(__tmp_90 = (*v).begin())
                            as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                    ) {
                        (__tmp_85, __tmp_89) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_85).bind_lvalue_const(),
                                (__tmp_89).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_94 = {
            (is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_94));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_93,) => {
            (*__tmp_93).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_93)
        }
    } as *mut Stream),)
    {
        (__tmp_92,) => {
            (*__tmp_92).put(
                (is_gteq(CxxVector::compare_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_92)
        }
    } as *mut Stream),)
    {
        (__tmp_91,) => {
            (*__tmp_91).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_95: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_95 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_96 = (*v).end()))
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
        temporary!(__tmp_99: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_100: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_97: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_97, Constructor::construct((&raw mut __tmp_97), ((temporary!(__tmp_98, {let __it = (temporary!(__tmp_99 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_100 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_98), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_98), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_98).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_98).bind_lvalue()); <CxxVector<Vec<libc::c_char>>  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_98).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_98).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_101, Constructor::construct((&raw mut __tmp_101), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_104: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_105: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_103,) => {
                    (*__tmp_103).put(
                        ({
                            temporary!(__tmp_104 = (*v).begin());
                            temporary!(__tmp_105 = (*v).end());
                            binary_search_60(
                                ParameterObject::bind(&mut __tmp_104),
                                ParameterObject::bind(&mut __tmp_105),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_103)
                }
            } as *mut Stream),)
            {
                (__tmp_102,) => {
                    (*__tmp_102).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_61(v: ParameterObject<CxxVector<(Vec<libc::c_char>, i32)>>) {
    let v = (v.as_ptr() as *mut CxxVector<(Vec<libc::c_char>, i32)>);
    object!(x, ((Vec<libc::c_char>, i32)), |x| Constructor::construct(
        (x),
        ((&mut *(*v).element((1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_110: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_111: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_109: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_113: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_114: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_107 = {
                ((match (
                    (temporary!(__tmp_109, {
                        let __it = (temporary!(__tmp_110 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_111 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_109), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_107));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_106,) => {
                (*__tmp_106).put(
                    (({
                        temporary!(__tmp_113 = (*v).begin());
                        temporary!(__tmp_114 = (*v).end());
                        count_62(
                            ParameterObject::bind(&mut __tmp_113),
                            ParameterObject::bind(&mut __tmp_114),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_119: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_120: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_118: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_124: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_125: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_123: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_127: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_116 = {
                ((match (
                    (temporary!(__tmp_118, {
                        let __it = (temporary!(__tmp_119 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_120 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_118), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_118).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_118).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                ) {
                    (__tmp_117, __tmp_121) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_117).bind_lvalue_const(),
                            (__tmp_121).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_116));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_115,) => {
                (*__tmp_115).put(
                    ((match (
                        (temporary!(
                            __tmp_123,
                            ({
                                temporary!(__tmp_124 = (*v).begin());
                                temporary!(__tmp_125 = (*v).end());
                                min_element_63(
                                    &raw mut __tmp_123,
                                    ParameterObject::bind(&mut __tmp_124),
                                    ParameterObject::bind(&mut __tmp_125),
                                )
                            })
                        )
                            as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                        (temporary!(__tmp_127 = (*v).begin())
                            as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                    ) {
                        (__tmp_122, __tmp_126) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_122).bind_lvalue_const(),
                                (__tmp_126).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_131 = {
            (LessThanComparable::is_less(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_131));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_130,) => {
            (*__tmp_130).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_130)
        }
    } as *mut Stream),)
    {
        (__tmp_129,) => {
            (*__tmp_129).put(
                (!LessThanComparable::is_less(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_129)
        }
    } as *mut Stream),)
    {
        (__tmp_128,) => {
            (*__tmp_128).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_132: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_133: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_132 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_133 = (*v).end()))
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
        temporary!(__tmp_136: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_137: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_135: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_134: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_138: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_134,
                Constructor::construct(
                    (&raw mut __tmp_134),
                    ((temporary!(__tmp_135, {
                        let __it = (temporary!(__tmp_136 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_137 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_135), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_135),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_135).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_135).bind_lvalue(),
                                    );
                                    <(Vec<libc::c_char>, i32) as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_135).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_135).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_138,
                Constructor::construct(
                    (&raw mut __tmp_138),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_141: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_142: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_140,) => {
                    (*__tmp_140).put(
                        ({
                            temporary!(__tmp_141 = (*v).begin());
                            temporary!(__tmp_142 = (*v).end());
                            binary_search_64(
                                ParameterObject::bind(&mut __tmp_141),
                                ParameterObject::bind(&mut __tmp_142),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_140)
                }
            } as *mut Stream),)
            {
                (__tmp_139,) => {
                    (*__tmp_139).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_65(v: ParameterObject<CxxVector<(i32, Vec<libc::c_char>)>>) {
    let v = (v.as_ptr() as *mut CxxVector<(i32, Vec<libc::c_char>)>);
    object!(x, ((i32, Vec<libc::c_char>)), |x| Constructor::construct(
        (x),
        ((&mut *(*v).element((1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_147: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_148: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_146: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_150: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_151: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_144 = {
                ((match (
                    (temporary!(__tmp_146, {
                        let __it = (temporary!(__tmp_147 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_148 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_146), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_144));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_143,) => {
                (*__tmp_143).put(
                    (({
                        temporary!(__tmp_150 = (*v).begin());
                        temporary!(__tmp_151 = (*v).end());
                        count_66(
                            ParameterObject::bind(&mut __tmp_150),
                            ParameterObject::bind(&mut __tmp_151),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_156: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_157: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_155: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_161: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_162: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_160: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_164: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_153 = {
                ((match (
                    (temporary!(__tmp_155, {
                        let __it = (temporary!(__tmp_156 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_157 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_155), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_155).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_155).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                ) {
                    (__tmp_154, __tmp_158) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_154).bind_lvalue_const(),
                            (__tmp_158).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_153));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_152,) => {
                (*__tmp_152).put(
                    ((match (
                        (temporary!(
                            __tmp_160,
                            ({
                                temporary!(__tmp_161 = (*v).begin());
                                temporary!(__tmp_162 = (*v).end());
                                min_element_67(
                                    &raw mut __tmp_160,
                                    ParameterObject::bind(&mut __tmp_161),
                                    ParameterObject::bind(&mut __tmp_162),
                                )
                            })
                        )
                            as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                        (temporary!(__tmp_164 = (*v).begin())
                            as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                    ) {
                        (__tmp_159, __tmp_163) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_159).bind_lvalue_const(),
                                (__tmp_163).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_168 = {
            (LessThanComparable::is_less(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_168));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_167,) => {
            (*__tmp_167).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_167)
        }
    } as *mut Stream),)
    {
        (__tmp_166,) => {
            (*__tmp_166).put(
                (!LessThanComparable::is_less(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_166)
        }
    } as *mut Stream),)
    {
        (__tmp_165,) => {
            (*__tmp_165).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_169: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_170: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_169 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_170 = (*v).end()))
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
        temporary!(__tmp_173: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_174: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_172: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_171: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_175: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_171,
                Constructor::construct(
                    (&raw mut __tmp_171),
                    ((temporary!(__tmp_172, {
                        let __it = (temporary!(__tmp_173 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_174 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_172), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_172),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_172).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_172).bind_lvalue(),
                                    );
                                    <(i32, Vec<libc::c_char>) as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_172).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_172).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_175,
                Constructor::construct(
                    (&raw mut __tmp_175),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_178: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_179: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_177,) => {
                    (*__tmp_177).put(
                        ({
                            temporary!(__tmp_178 = (*v).begin());
                            temporary!(__tmp_179 = (*v).end());
                            binary_search_68(
                                ParameterObject::bind(&mut __tmp_178),
                                ParameterObject::bind(&mut __tmp_179),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_177)
                }
            } as *mut Stream),)
            {
                (__tmp_176,) => {
                    (*__tmp_176).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_69(v: ParameterObject<CxxVector<[Vec<libc::c_char>; 2]>>) {
    let v = (v.as_ptr() as *mut CxxVector<[Vec<libc::c_char>; 2]>);
    object!(x, ([Vec<libc::c_char>; 2]), |x| Constructor::construct(
        (x),
        ((&raw const *(&mut *(*v).element((1_usize)))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_184: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_185: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_183: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_187: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_188: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_181 = {
                ((match (
                    (temporary!(__tmp_183, {
                        let __it = (temporary!(__tmp_184 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_185 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_183), (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_181));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_180,) => {
                (*__tmp_180).put(
                    (({
                        temporary!(__tmp_187 = (*v).begin());
                        temporary!(__tmp_188 = (*v).end());
                        count_70(
                            ParameterObject::bind(&mut __tmp_187),
                            ParameterObject::bind(&mut __tmp_188),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_193: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_194: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_192: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_198: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_199: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_197: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_201: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_190 = {
                ((match (
                    (temporary!(__tmp_192, {
                        let __it = (temporary!(__tmp_193 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_194 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_192), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_192).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_192).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                ) {
                    (__tmp_191, __tmp_195) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_191).bind_lvalue_const(),
                            (__tmp_195).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_190));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_189,) => {
                (*__tmp_189).put(
                    ((match (
                        (temporary!(
                            __tmp_197,
                            ({
                                temporary!(__tmp_198 = (*v).begin());
                                temporary!(__tmp_199 = (*v).end());
                                min_element_71(
                                    &raw mut __tmp_197,
                                    ParameterObject::bind(&mut __tmp_198),
                                    ParameterObject::bind(&mut __tmp_199),
                                )
                            })
                        )
                            as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                        (temporary!(__tmp_201 = (*v).begin())
                            as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                    ) {
                        (__tmp_196, __tmp_200) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_196).bind_lvalue_const(),
                                (__tmp_200).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_205 = {
            (is_lt(array_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_205));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_204,) => {
            (*__tmp_204).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_204)
        }
    } as *mut Stream),)
    {
        (__tmp_203,) => {
            (*__tmp_203).put(
                (is_gteq(array_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_203)
        }
    } as *mut Stream),)
    {
        (__tmp_202,) => {
            (*__tmp_202).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_206: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_207: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_206 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_207 = (*v).end()))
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
        temporary!(__tmp_210: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_211: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_209: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_208: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_212: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_208,
                Constructor::construct(
                    (&raw mut __tmp_208),
                    ((temporary!(__tmp_209, {
                        let __it = (temporary!(__tmp_210 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_211 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_209), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_209),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_209).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_209).bind_lvalue(),
                                    );
                                    <[Vec<libc::c_char>; 2] as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_209).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_209).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_212,
                Constructor::construct(
                    (&raw mut __tmp_212),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_215: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_216: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_214,) => {
                    (*__tmp_214).put(
                        ({
                            temporary!(__tmp_215 = (*v).begin());
                            temporary!(__tmp_216 = (*v).end());
                            binary_search_72(
                                ParameterObject::bind(&mut __tmp_215),
                                ParameterObject::bind(&mut __tmp_216),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_214)
                }
            } as *mut Stream),)
            {
                (__tmp_213,) => {
                    (*__tmp_213).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_73(v: ParameterObject<CxxVector<[i32; 2]>>) {
    let v = (v.as_ptr() as *mut CxxVector<[i32; 2]>);
    object!(x, ([i32; 2]), |x| Constructor::construct(
        (x),
        ((&raw const *(&mut *(*v).element((1_usize)))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_221: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_222: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_220: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_224: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_225: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_218 = {
                ((match (
                    (temporary!(__tmp_220, {
                        let __it = (temporary!(__tmp_221 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_222 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_220), (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<[i32; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[i32; 2]>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_218));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_217,) => {
                (*__tmp_217).put(
                    (({
                        temporary!(__tmp_224 = (*v).begin());
                        temporary!(__tmp_225 = (*v).end());
                        count_74(
                            ParameterObject::bind(&mut __tmp_224),
                            ParameterObject::bind(&mut __tmp_225),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_230: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_231: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_229: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_235: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_236: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_234: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_238: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_227 = {
                ((match (
                    (temporary!(__tmp_229, {
                        let __it = (temporary!(__tmp_230 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_231 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_229), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_229).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_229).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<[i32; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[i32; 2]>),
                ) {
                    (__tmp_228, __tmp_232) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_228).bind_lvalue_const(),
                            (__tmp_232).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_227));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_226,) => {
                (*__tmp_226).put(
                    ((match (
                        (temporary!(
                            __tmp_234,
                            ({
                                temporary!(__tmp_235 = (*v).begin());
                                temporary!(__tmp_236 = (*v).end());
                                min_element_75(
                                    &raw mut __tmp_234,
                                    ParameterObject::bind(&mut __tmp_235),
                                    ParameterObject::bind(&mut __tmp_236),
                                )
                            })
                        ) as *const RandomAccessIterator<[i32; 2]>),
                        (temporary!(__tmp_238 = (*v).begin())
                            as *const RandomAccessIterator<[i32; 2]>),
                    ) {
                        (__tmp_233, __tmp_237) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_233).bind_lvalue_const(),
                                (__tmp_237).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_242 = {
            (is_lt(array_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_242));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_241,) => {
            (*__tmp_241).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_241)
        }
    } as *mut Stream),)
    {
        (__tmp_240,) => {
            (*__tmp_240).put(
                (is_gteq(array_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_240)
        }
    } as *mut Stream),)
    {
        (__tmp_239,) => {
            (*__tmp_239).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_243: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_244: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_243 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_244 = (*v).end()))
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
        temporary!(__tmp_247: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_248: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_246: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_245: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_249: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_245,
                Constructor::construct(
                    (&raw mut __tmp_245),
                    ((temporary!(__tmp_246, {
                        let __it = (temporary!(__tmp_247 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_248 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_246), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_246),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_246).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_246).bind_lvalue(),
                                    );
                                    <[i32; 2] as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_246).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_246).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_249,
                Constructor::construct(
                    (&raw mut __tmp_249),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_252: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_253: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_251,) => {
                    (*__tmp_251).put(
                        ({
                            temporary!(__tmp_252 = (*v).begin());
                            temporary!(__tmp_253 = (*v).end());
                            binary_search_76(
                                ParameterObject::bind(&mut __tmp_252),
                                ParameterObject::bind(&mut __tmp_253),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_251)
                }
            } as *mut Stream),)
            {
                (__tmp_250,) => {
                    (*__tmp_250).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_77(
    v: ParameterObject<
        CxxVector<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) {
    let v = (v.as_ptr()
        as *mut CxxVector<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let mut x: std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ =
        (*(*v).element((1_usize))).clone();
    let _dtor_x = DestroyGuard::new(&raw mut x);
    {
        temporary!(__tmp_258: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_259: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_257: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_261: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_262: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_255 = {
                ( ( match ((temporary!(__tmp_257, {let __it = (temporary!(__tmp_258 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_259 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ((&x )).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct((&raw mut __tmp_257), (__it.bind_rvalue(),));} ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ),) { (__tmp_256, __tmp_260,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_256 ).bind_lvalue_const(), (__tmp_260 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_255));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_254,) => {
                (*__tmp_254).put(
                    (({
                        temporary!(__tmp_261 = (*v).begin());
                        temporary!(__tmp_262 = (*v).end());
                        count_78(
                            ParameterObject::bind(&mut __tmp_261),
                            ParameterObject::bind(&mut __tmp_262),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_267: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_268: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_266: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_272: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_273: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_271: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_275: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_264 = {
                ( ( match ((temporary!(__tmp_266, {let __it = (temporary!(__tmp_267 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_268 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); Constructor::construct((&raw mut __tmp_266), (__it.bind_lvalue_const(),)); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if LessThanComparable::is_less( Indirection::indirection((&raw mut __tmp_266).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { CopyAssignable::copy_assign((&raw mut __tmp_266).bind_lvalue(), __it.bind_lvalue_const()); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } }} ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ),) { (__tmp_265, __tmp_269,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_265 ).bind_lvalue_const(), (__tmp_269 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_264));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_263,) => {
                (( * __tmp_263 ) ).put((( ( match ((temporary!(__tmp_271, ( { temporary!(__tmp_272 = (( * v ) ).begin() ); temporary!(__tmp_273 = (( * v ) ).end() ); min_element_79 ( &raw mut __tmp_271 , ParameterObject::bind(& mut __tmp_272) , ParameterObject::bind(& mut __tmp_273) , ) } ) ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), (temporary!(__tmp_275 = (( * v ) ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ),) { (__tmp_270, __tmp_274,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_270 ).bind_lvalue_const(), (__tmp_274 ).bind_lvalue_const()); __r} } } ) as i64 ) ));
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_279 = {
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((0_usize ))) ;
                    let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((1_usize ))) ;
                    operator_cmp_16(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_279));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_278,) => {
            (( * __tmp_278 ) ).put((( ( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((0_usize ))) ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((2_usize ))) ; operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
            &raw mut (*__tmp_278)
        }
    } as *mut Stream),)
    {
        (__tmp_277,) => {
            (( * __tmp_277 ) ).put((( libcc2rs::is_gteq((( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((1_usize ))) ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((2_usize ))) ; operator_cmp_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) )) ) ));
            &raw mut (*__tmp_277)
        }
    } as *mut Stream),)
    {
        (__tmp_276,) => {
            (( * __tmp_276 ) ).put((( ( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((0_usize ))) ; operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
        }
    };
    {
        temporary!(__tmp_280: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_281: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_280 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_281 = (*v).end()))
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
        temporary!(__tmp_284: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_285: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_283: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_282: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_286: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_282, Constructor::construct((&raw mut __tmp_282), ((temporary!(__tmp_283, {let __it = (temporary!(__tmp_284 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_285 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_283), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_283), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_283).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_283).bind_lvalue()); <std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_283).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_283).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_286, Constructor::construct((&raw mut __tmp_286), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_289: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_290: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_288,) => {
                    (*__tmp_288).put(
                        ({
                            temporary!(__tmp_289 = (*v).begin());
                            temporary!(__tmp_290 = (*v).end());
                            binary_search_80(
                                ParameterObject::bind(&mut __tmp_289),
                                ParameterObject::bind(&mut __tmp_290),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_288)
                }
            } as *mut Stream),)
            {
                (__tmp_287,) => {
                    (( * __tmp_287 ) ).put((( ( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((1_usize ))) ; operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_81(
    v : ParameterObject<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let v = (v.as_ptr() as *mut CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    object!(x, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(LvalueRef::bind(& (*(( * v ) ).element((1_usize ))) )));
    {
        temporary!(__tmp_295: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_296: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_294: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_298: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_299: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_292 = {
                ( ( match ((temporary!(__tmp_294, {let __it = (temporary!(__tmp_295 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_296 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ((&x )).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct((&raw mut __tmp_294), (__it.bind_rvalue(),));} ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ),) { (__tmp_293, __tmp_297,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_293 ).bind_lvalue_const(), (__tmp_297 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_292));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_291,) => {
                (*__tmp_291).put(
                    (({
                        temporary!(__tmp_298 = (*v).begin());
                        temporary!(__tmp_299 = (*v).end());
                        count_82(
                            ParameterObject::bind(&mut __tmp_298),
                            ParameterObject::bind(&mut __tmp_299),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_304: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_305: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_303: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_309: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_310: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_308: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_312: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_301 = {
                ( ( match ((temporary!(__tmp_303, {let __it = (temporary!(__tmp_304 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_305 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); Constructor::construct((&raw mut __tmp_303), (__it.bind_lvalue_const(),)); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if LessThanComparable::is_less( Indirection::indirection((&raw mut __tmp_303).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { CopyAssignable::copy_assign((&raw mut __tmp_303).bind_lvalue(), __it.bind_lvalue_const()); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } }} ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ),) { (__tmp_302, __tmp_306,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_302 ).bind_lvalue_const(), (__tmp_306 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_301));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_300,) => {
                (( * __tmp_300 ) ).put((( ( match ((temporary!(__tmp_308, ( { temporary!(__tmp_309 = (( * v ) ).begin() ); temporary!(__tmp_310 = (( * v ) ).end() ); min_element_83 ( &raw mut __tmp_308 , ParameterObject::bind(& mut __tmp_309) , ParameterObject::bind(& mut __tmp_310) , ) } ) ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), (temporary!(__tmp_312 = (( * v ) ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ),) { (__tmp_307, __tmp_311,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_307 ).bind_lvalue_const(), (__tmp_311 ).bind_lvalue_const()); __r} } } ) as i64 ) ));
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_316 = {
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((0_usize ))) ;
                    let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((1_usize ))) ;
                    operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_316));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_315,) => {
            (( * __tmp_315 ) ).put((( ( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((0_usize ))) ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((2_usize ))) ; operator_eq_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
            &raw mut (*__tmp_315)
        }
    } as *mut Stream),)
    {
        (__tmp_314,) => {
            (( * __tmp_314 ) ).put((( libcc2rs::is_gteq((( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((1_usize ))) ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((2_usize ))) ; operator_cmp_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) )) ) ));
            &raw mut (*__tmp_314)
        }
    } as *mut Stream),)
    {
        (__tmp_313,) => {
            (( * __tmp_313 ) ).put((( ( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((0_usize ))) ; operator_eq_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
        }
    };
    {
        temporary!(__tmp_317: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_318: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_317 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_318 = (*v).end()))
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
        temporary!(__tmp_321: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_322: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_320: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_319: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_323: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_319, Constructor::construct((&raw mut __tmp_319), ((temporary!(__tmp_320, {let __it = (temporary!(__tmp_321 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_322 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_320), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_320), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_320).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_320).bind_lvalue()); <std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_320).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_320).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_323, Constructor::construct((&raw mut __tmp_323), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_326: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_327: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_325,) => {
                    (*__tmp_325).put(
                        ({
                            temporary!(__tmp_326 = (*v).begin());
                            temporary!(__tmp_327 = (*v).end());
                            binary_search_84(
                                ParameterObject::bind(&mut __tmp_326),
                                ParameterObject::bind(&mut __tmp_327),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_325)
                }
            } as *mut Stream),)
            {
                (__tmp_324,) => {
                    (( * __tmp_324 ) ).put((( ( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((1_usize ))) ; operator_eq_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_85(v: ParameterObject<CxxVector<std_list_int__std_allocator_int__>>) {
    let v = (v.as_ptr() as *mut CxxVector<std_list_int__std_allocator_int__>);
    object!(
        x,
        std_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(
            &(*(*v).element((1_usize)))
        ))
    );
    {
        temporary!(__tmp_332: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_333: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_331: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_335: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_336: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_329 = {
                ((match (
                    (temporary!(__tmp_331, {
                        let __it = (temporary!(__tmp_332 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_333 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_331), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_329));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_328,) => {
                (*__tmp_328).put(
                    (({
                        temporary!(__tmp_335 = (*v).begin());
                        temporary!(__tmp_336 = (*v).end());
                        count_86(
                            ParameterObject::bind(&mut __tmp_335),
                            ParameterObject::bind(&mut __tmp_336),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_341: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_342: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_340: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_346: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_347: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_345: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_349: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_338 = {
                ((match (
                    (temporary!(__tmp_340, {
                        let __it = (temporary!(__tmp_341 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_342 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_340), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_340).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_340).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                ) {
                    (__tmp_339, __tmp_343) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_339).bind_lvalue_const(),
                            (__tmp_343).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_338));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_337,) => {
                (*__tmp_337).put(
                    ((match (
                        (temporary!(
                            __tmp_345,
                            ({
                                temporary!(__tmp_346 = (*v).begin());
                                temporary!(__tmp_347 = (*v).end());
                                min_element_87(
                                    &raw mut __tmp_345,
                                    ParameterObject::bind(&mut __tmp_346),
                                    ParameterObject::bind(&mut __tmp_347),
                                )
                            })
                        )
                            as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                        (temporary!(__tmp_349 = (*v).begin())
                            as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                    ) {
                        (__tmp_344, __tmp_348) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_344).bind_lvalue_const(),
                                (__tmp_348).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_353 = {
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element((0_usize)));
                    let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element((1_usize)));
                    operator_cmp_52(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_353));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_352,) => {
            (*__tmp_352).put(
                ({
                    let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element((0_usize)));
                    let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element((2_usize)));
                    operator_eq_51(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            );
            &raw mut (*__tmp_352)
        }
    } as *mut Stream),)
    {
        (__tmp_351,) => {
            (*__tmp_351).put(
                (libcc2rs::is_gteq(
                    ({
                        let _a: *const std_list_int__std_allocator_int__ =
                            &(*(*v).element((1_usize)));
                        let _b: *const std_list_int__std_allocator_int__ =
                            &(*(*v).element((2_usize)));
                        operator_cmp_52(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }),
                )),
            );
            &raw mut (*__tmp_351)
        }
    } as *mut Stream),)
    {
        (__tmp_350,) => {
            (*__tmp_350).put(
                ({
                    let _a: *const std_list_int__std_allocator_int__ = {
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    };
                    let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element((0_usize)));
                    operator_eq_51(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            );
        }
    };
    {
        temporary!(__tmp_354: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_355: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_354 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_355 = (*v).end()))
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
        temporary!(__tmp_358: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_359: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_357: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_356: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_360: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_356, Constructor::construct((&raw mut __tmp_356), ((temporary!(__tmp_357, {let __it = (temporary!(__tmp_358 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_359 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_357), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_357), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_357).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_357).bind_lvalue()); <std_list_int__std_allocator_int__  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_357).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_357).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_360, Constructor::construct((&raw mut __tmp_360), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_363: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_364: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_362,) => {
                    (*__tmp_362).put(
                        ({
                            temporary!(__tmp_363 = (*v).begin());
                            temporary!(__tmp_364 = (*v).end());
                            binary_search_88(
                                ParameterObject::bind(&mut __tmp_363),
                                ParameterObject::bind(&mut __tmp_364),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_362)
                }
            } as *mut Stream),)
            {
                (__tmp_361,) => {
                    (*__tmp_361).put(
                        ({
                            let _a: *const std_list_int__std_allocator_int__ = {
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                                &(*(*v).element((1_usize)));
                            operator_eq_51(LvalueRef::bind(_a), LvalueRef::bind(_b))
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_89(
    v: ParameterObject<CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let v = (v.as_ptr() as *mut CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    object!(
        x,
        (CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>),
        |x| Constructor::construct((x), ((&mut *(*v).element((1_usize))).bind_lvalue_const(),))
    );
    {
        temporary!(__tmp_369: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_370: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_368: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_372: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_373: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_366 = {
                ((match (
                    (temporary!(__tmp_368, {
                        let __it = (temporary!(__tmp_369 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_370 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_368), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >),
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
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_366));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_365,) => {
                (*__tmp_365).put(
                    (({
                        temporary!(__tmp_372 = (*v).begin());
                        temporary!(__tmp_373 = (*v).end());
                        count_90(
                            ParameterObject::bind(&mut __tmp_372),
                            ParameterObject::bind(&mut __tmp_373),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_378: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_379: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_377: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_383: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_384: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_382: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_386: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_375 = {
                ((match (
                    (temporary!(__tmp_377, {
                        let __it = (temporary!(__tmp_378 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_379 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_377), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_377).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_377).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    })
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >),
                ) {
                    (__tmp_376, __tmp_380) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_376).bind_lvalue_const(),
                            (__tmp_380).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_375));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_374,) => {
                (*__tmp_374).put(
                    ((match (
                        (temporary!(
                            __tmp_382,
                            ({
                                temporary!(__tmp_383 = (*v).begin());
                                temporary!(__tmp_384 = (*v).end());
                                min_element_91(
                                    &raw mut __tmp_382,
                                    ParameterObject::bind(&mut __tmp_383),
                                    ParameterObject::bind(&mut __tmp_384),
                                )
                            })
                        )
                            as *const RandomAccessIterator<
                                CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                            >),
                        (temporary!(__tmp_386 = (*v).begin())
                            as *const RandomAccessIterator<
                                CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                            >),
                    ) {
                        (__tmp_381, __tmp_385) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_381).bind_lvalue_const(),
                                (__tmp_385).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_390 = {
            (is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_390));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_389,) => {
            (*__tmp_389).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_389)
        }
    } as *mut Stream),)
    {
        (__tmp_388,) => {
            (*__tmp_388).put(
                (is_gteq(CxxVector::compare_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_388)
        }
    } as *mut Stream),)
    {
        (__tmp_387,) => {
            (*__tmp_387).put(
                (Cpp17EqualityComparable::is_equal(
                    ({
                        let __a: *const _ = (&mut *(*v).element((0_usize)));
                        let __b: *const _ = (&mut *(*v).element((1_usize)));
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                    .bind_lvalue_const(),
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                )),
            );
        }
    };
    {
        temporary!(__tmp_391: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_392: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_391 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_392 = (*v).end()))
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
        temporary!(__tmp_395: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_396: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_394: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_393: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_397: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_393, Constructor::construct((&raw mut __tmp_393), ((temporary!(__tmp_394, {let __it = (temporary!(__tmp_395 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_396 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_394), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_394), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_394).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_394).bind_lvalue()); <CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_394).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_394).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_397, Constructor::construct((&raw mut __tmp_397), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_400: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_401: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_399,) => {
                    (*__tmp_399).put(
                        ({
                            temporary!(__tmp_400 = (*v).begin());
                            temporary!(__tmp_401 = (*v).end());
                            binary_search_92(
                                ParameterObject::bind(&mut __tmp_400),
                                ParameterObject::bind(&mut __tmp_401),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_399)
                }
            } as *mut Stream),)
            {
                (__tmp_398,) => {
                    (*__tmp_398).put(
                        (Cpp17EqualityComparable::is_equal(
                            ({
                                let __a: *const _ = (&mut *(*v).element((0_usize)));
                                let __b: *const _ = (&mut *(*v).element((1_usize)));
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
                            (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                        )),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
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
        temporary!(__tmp_403: [ CxxVector<i32> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_402: CxxVector<CxxVector<i32>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_402,
                Constructor::construct(
                    (&raw mut __tmp_402),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_403, {
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_403)[0]),
                                ((&mut (CxxInitializerList::new(
                                    (&mut ([3, 1]) as *const i32),
                                    2,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_403)[1]),
                                (
                                    (&mut (CxxInitializerList::new((&mut ([2]) as *const i32), 1)))
                                        .bind_parameter_object(),
                                ),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_403)[2]),
                                ((&mut (CxxInitializerList::new(
                                    (&mut ([3, 1]) as *const i32),
                                    2,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct((&raw mut (*&raw mut __tmp_403)[3]), ());
                        }) as *const CxxVector<i32>),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_53(ParameterObject::bind(&mut __tmp_402))
        })
    };
    {
        temporary!(__tmp_406: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_407: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_408: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_409: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_405: [ CxxVector<Vec<libc::c_char>> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_404: CxxVector<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_404,
                Constructor::construct(
                    (&raw mut __tmp_404),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_405, {
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_405)[0]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_406 = [std::slice::from_raw_parts(
                                            (c"b".as_ptr()),
                                            (0..)
                                                .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec(),]
                                    )
                                        as *const Vec<libc::c_char>),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_405)[1]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_407 = [
                                            std::slice::from_raw_parts(
                                                (c"a".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                            std::slice::from_raw_parts(
                                                (c"c".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec(),
                                        ]
                                    )
                                        as *const Vec<libc::c_char>),
                                    2,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_405)[2]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_408 = [std::slice::from_raw_parts(
                                            (c"b".as_ptr()),
                                            (0..)
                                                .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec(),]
                                    )
                                        as *const Vec<libc::c_char>),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_405)[3]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_409 = [std::slice::from_raw_parts(
                                            (c"a".as_ptr()),
                                            (0..)
                                                .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec(),]
                                    )
                                        as *const Vec<libc::c_char>),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                        }) as *const CxxVector<Vec<libc::c_char>>),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_57(ParameterObject::bind(&mut __tmp_404))
        })
    };
    {
        temporary!(__tmp_411: [ (Vec<libc::c_char>, i32) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_410: CxxVector<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_410,
                Constructor::construct(
                    (&raw mut __tmp_410),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_411 = [
                                (
                                    (std::slice::from_raw_parts(
                                        (c"b".as_ptr()),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()),
                                    (1)
                                ),
                                (
                                    (std::slice::from_raw_parts(
                                        (c"a".as_ptr()),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()),
                                    (9)
                                ),
                                (
                                    (std::slice::from_raw_parts(
                                        (c"b".as_ptr()),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()),
                                    (1)
                                ),
                                (
                                    (std::slice::from_raw_parts(
                                        (c"a".as_ptr()),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()),
                                    (2)
                                ),
                            ]
                        ) as *const (Vec<libc::c_char>, i32)),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_61(ParameterObject::bind(&mut __tmp_410))
        })
    };
    {
        temporary!(__tmp_413: [ (i32, Vec<libc::c_char>) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_412: CxxVector<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_412,
                Constructor::construct(
                    (&raw mut __tmp_412),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_413 = [
                                (
                                    (2),
                                    (std::slice::from_raw_parts(
                                        (c"x".as_ptr()),
                                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec())
                                ),
                                (
                                    (1),
                                    (std::slice::from_raw_parts(
                                        (c"z".as_ptr()),
                                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec())
                                ),
                                (
                                    (2),
                                    (std::slice::from_raw_parts(
                                        (c"x".as_ptr()),
                                        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec())
                                ),
                                (
                                    (1),
                                    (std::slice::from_raw_parts(
                                        (c"y".as_ptr()),
                                        (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec())
                                ),
                            ]
                        ) as *const (i32, Vec<libc::c_char>)),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_65(ParameterObject::bind(&mut __tmp_412))
        })
    };
    {
        temporary!(__tmp_415: [ [Vec<libc::c_char>; 2] ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_414: CxxVector<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_414,
                Constructor::construct(
                    (&raw mut __tmp_414),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_415 = [
                                ([
                                    std::slice::from_raw_parts(
                                        (c"b".as_ptr()),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        (c"a".as_ptr()),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ]),
                                ([
                                    std::slice::from_raw_parts(
                                        (c"a".as_ptr()),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        (c"b".as_ptr()),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ]),
                                ([
                                    std::slice::from_raw_parts(
                                        (c"b".as_ptr()),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        (c"a".as_ptr()),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ]),
                                ([
                                    std::slice::from_raw_parts(
                                        (c"".as_ptr()),
                                        (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                    std::slice::from_raw_parts(
                                        (c"z".as_ptr()),
                                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                ]),
                            ]
                        ) as *const [Vec<libc::c_char>; 2]),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_69(ParameterObject::bind(&mut __tmp_414))
        })
    };
    {
        temporary!(__tmp_416: CxxVector<[i32; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_416,
                Constructor::construct(
                    (&raw mut __tmp_416),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([([2, 1,]), ([1, 2,]), ([2, 1,]), ([0, 5,]),]) as *const [i32; 2]),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_73(ParameterObject::bind(&mut __tmp_416))
        })
    };
    {
        temporary!(__tmp_419: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_420: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_421: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_422: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_418: [ std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_417: CxxVector<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_417, Constructor::construct((&raw mut __tmp_417), ((& mut (CxxInitializerList::new(((temporary!(__tmp_418, { std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_418)[0], & std::mem::transmute(*b"b\0") , RvalueRef::bind(temporary!(__tmp_419 = 1 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_418)[1], & std::mem::transmute(*b"a\0") , RvalueRef::bind(temporary!(__tmp_420 = 9 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_418)[2], & std::mem::transmute(*b"b\0") , RvalueRef::bind(temporary!(__tmp_421 = 1 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_418)[3], & std::mem::transmute(*b"a\0") , RvalueRef::bind(temporary!(__tmp_422 = 2 ) )) ;
} )  as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ )), 4) )).bind_parameter_object(),)) );
            run_77(ParameterObject::bind(&mut __tmp_417))
        })
    };
    {
        temporary!(__tmp_426: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_425: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_427: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_429: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_428: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_430: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_432: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_431: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_433: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_435: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_434: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_436: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_424: [ std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_423: CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_423, Constructor::construct((&raw mut __tmp_423), ((& mut (CxxInitializerList::new(((temporary!(__tmp_424, { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_424)[0], ParameterObject::bind(temporary!(__tmp_425 = CxxInitializerList::new(((temporary!(__tmp_426 = [ std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) , LvalueRef::bind(temporary!(__tmp_427 = CxxAllocator::zero_init() ) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_424)[1], ParameterObject::bind(temporary!(__tmp_428 = CxxInitializerList::new(((temporary!(__tmp_429 = [ std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 2) )) , LvalueRef::bind(temporary!(__tmp_430 = CxxAllocator::zero_init() ) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_424)[2], ParameterObject::bind(temporary!(__tmp_431 = CxxInitializerList::new(((temporary!(__tmp_432 = [ std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) , LvalueRef::bind(temporary!(__tmp_433 = CxxAllocator::zero_init() ) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(&raw mut (*&raw mut __tmp_424)[3], ParameterObject::bind(temporary!(__tmp_434 = CxxInitializerList::new(((temporary!(__tmp_435 = [ std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) , LvalueRef::bind(temporary!(__tmp_436 = CxxAllocator::zero_init() ) )) ;
} )  as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ )), 4) )).bind_parameter_object(),)) );
            run_81(ParameterObject::bind(&mut __tmp_423))
        })
    };
    {
        temporary!(__tmp_440: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_439: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_441: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_443: [ i32 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_442: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_444: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_446: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_445: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_447: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_438: [ std_list_int__std_allocator_int__ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_437: CxxVector<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_437,
                Constructor::construct(
                    (&raw mut __tmp_437),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_438, {
                            std_list_int__std_allocator_int__::constructor_6(
                                &raw mut (*&raw mut __tmp_438)[0],
                                ParameterObject::bind(temporary!(
                                    __tmp_439 = CxxInitializerList::new(
                                        (temporary!(__tmp_440 = [3, 1,]) as *const i32),
                                        2
                                    )
                                )),
                                LvalueRef::bind(temporary!(__tmp_441 = CxxAllocator::zero_init())),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                &raw mut (*&raw mut __tmp_438)[1],
                                ParameterObject::bind(temporary!(
                                    __tmp_442 = CxxInitializerList::new(
                                        (temporary!(__tmp_443 = [2,]) as *const i32),
                                        1
                                    )
                                )),
                                LvalueRef::bind(temporary!(__tmp_444 = CxxAllocator::zero_init())),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                &raw mut (*&raw mut __tmp_438)[2],
                                ParameterObject::bind(temporary!(
                                    __tmp_445 = CxxInitializerList::new(
                                        (temporary!(__tmp_446 = [3, 1,]) as *const i32),
                                        2
                                    )
                                )),
                                LvalueRef::bind(temporary!(__tmp_447 = CxxAllocator::zero_init())),
                            );
                            std_list_int__std_allocator_int__::constructor_1(
                                &raw mut (*&raw mut __tmp_438)[3],
                            );
                        }) as *const std_list_int__std_allocator_int__),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_85(ParameterObject::bind(&mut __tmp_437))
        })
    };
    {
        temporary!(__tmp_450: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_451: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_452: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_449: [ CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_448: CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_448,
                Constructor::construct(
                    (&raw mut __tmp_448),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_449, {
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_449)[0]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_450 = [(
                                            (std::slice::from_raw_parts(
                                                (c"b".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()),
                                            (std::slice::from_raw_parts(
                                                (c"c".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec())
                                        ),]
                                    )
                                        as *const (Vec<libc::c_char>, Vec<libc::c_char>)),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_449)[1]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_451 = [(
                                            (std::slice::from_raw_parts(
                                                (c"a".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"a".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()),
                                            (std::slice::from_raw_parts(
                                                (c"c".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec())
                                        ),]
                                    )
                                        as *const (Vec<libc::c_char>, Vec<libc::c_char>)),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_449)[2]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_452 = [(
                                            (std::slice::from_raw_parts(
                                                (c"b".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"b".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()),
                                            (std::slice::from_raw_parts(
                                                (c"c".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"c".as_ptr()).add(i) != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec())
                                        ),]
                                    )
                                        as *const (Vec<libc::c_char>, Vec<libc::c_char>)),
                                    1,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct((&raw mut (*&raw mut __tmp_449)[3]), ());
                        })
                            as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_89(ParameterObject::bind(&mut __tmp_448))
        })
    };
    0
}
pub unsafe fn advance_by_93(
    it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_94(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_95(
    it: LvalueRef<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_96(
    it: LvalueRef<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_97(
    it: LvalueRef<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_98(
    it: LvalueRef<RandomAccessIterator<[i32; 2]>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_99(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_100(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_101(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_102(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_103(it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    advance_by_93(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_104(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    advance_by_94(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_105(
    it: LvalueRef<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    advance_by_95(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_106(
    it: LvalueRef<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    advance_by_96(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_107(it: LvalueRef<RandomAccessIterator<[Vec<libc::c_char>; 2]>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    advance_by_97(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_108(it: LvalueRef<RandomAccessIterator<[i32; 2]>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    advance_by_98(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_109(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
) {
    let it = (it.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    advance_by_99(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_110(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    advance_by_100(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_111(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    advance_by_101(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_112(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut n: i64,
) {
    let it = (it.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    advance_by_102(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_113(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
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
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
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
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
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
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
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
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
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
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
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
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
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
pub unsafe fn distance_between_120(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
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
pub unsafe fn distance_between_121(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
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
pub unsafe fn distance_between_122(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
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
pub unsafe fn distance_123(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    {
        temporary!(__tmp_453: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_454: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_453,
                Constructor::construct((&raw mut __tmp_453), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_454,
                Constructor::construct((&raw mut __tmp_454), ((last).bind_lvalue_const(),))
            );
            distance_between_113(
                ParameterObject::bind(&mut __tmp_453),
                ParameterObject::bind(&mut __tmp_454),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_124(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    {
        temporary!(__tmp_455: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_456: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_455,
                Constructor::construct((&raw mut __tmp_455), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_456,
                Constructor::construct((&raw mut __tmp_456), ((last).bind_lvalue_const(),))
            );
            distance_between_114(
                ParameterObject::bind(&mut __tmp_455),
                ParameterObject::bind(&mut __tmp_456),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_125(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    {
        temporary!(__tmp_457: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_458: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_457,
                Constructor::construct((&raw mut __tmp_457), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_458,
                Constructor::construct((&raw mut __tmp_458), ((last).bind_lvalue_const(),))
            );
            distance_between_115(
                ParameterObject::bind(&mut __tmp_457),
                ParameterObject::bind(&mut __tmp_458),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_126(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    {
        temporary!(__tmp_459: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_460: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_459,
                Constructor::construct((&raw mut __tmp_459), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_460,
                Constructor::construct((&raw mut __tmp_460), ((last).bind_lvalue_const(),))
            );
            distance_between_116(
                ParameterObject::bind(&mut __tmp_459),
                ParameterObject::bind(&mut __tmp_460),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_127(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    {
        temporary!(__tmp_461: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_462: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_461,
                Constructor::construct((&raw mut __tmp_461), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_462,
                Constructor::construct((&raw mut __tmp_462), ((last).bind_lvalue_const(),))
            );
            distance_between_117(
                ParameterObject::bind(&mut __tmp_461),
                ParameterObject::bind(&mut __tmp_462),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_128(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    {
        temporary!(__tmp_463: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_464: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_463,
                Constructor::construct((&raw mut __tmp_463), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_464,
                Constructor::construct((&raw mut __tmp_464), ((last).bind_lvalue_const(),))
            );
            distance_between_118(
                ParameterObject::bind(&mut __tmp_463),
                ParameterObject::bind(&mut __tmp_464),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_129(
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
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    {
        temporary!(__tmp_465: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_466: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_465,
                Constructor::construct((&raw mut __tmp_465), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_466,
                Constructor::construct((&raw mut __tmp_466), ((last).bind_lvalue_const(),))
            );
            distance_between_119(
                ParameterObject::bind(&mut __tmp_465),
                ParameterObject::bind(&mut __tmp_466),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_130(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    {
        temporary!(__tmp_467: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_468: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_467,
                Constructor::construct((&raw mut __tmp_467), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_468,
                Constructor::construct((&raw mut __tmp_468), ((last).bind_lvalue_const(),))
            );
            distance_between_120(
                ParameterObject::bind(&mut __tmp_467),
                ParameterObject::bind(&mut __tmp_468),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_131(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    {
        temporary!(__tmp_469: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_470: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_469,
                Constructor::construct((&raw mut __tmp_469), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_470,
                Constructor::construct((&raw mut __tmp_470), ((last).bind_lvalue_const(),))
            );
            distance_between_121(
                ParameterObject::bind(&mut __tmp_469),
                ParameterObject::bind(&mut __tmp_470),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_132(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> isize {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    {
        temporary!(__tmp_471: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_472: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_471,
                Constructor::construct((&raw mut __tmp_471), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_472,
                Constructor::construct((&raw mut __tmp_472), ((last).bind_lvalue_const(),))
            );
            distance_between_122(
                ParameterObject::bind(&mut __tmp_471),
                ParameterObject::bind(&mut __tmp_472),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn count_54(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let value = (value.as_ptr() as *const CxxVector<i32>);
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
pub unsafe fn count_58(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let value = (value.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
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
pub unsafe fn count_62(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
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
pub unsafe fn count_66(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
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
pub unsafe fn count_70(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let value = (value.as_ptr() as *const [Vec<libc::c_char>; 2]);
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
pub unsafe fn count_74(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let value = (value.as_ptr() as *const [i32; 2]);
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
pub unsafe fn count_78(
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
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let value = (value.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_82(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let value = (value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                operator_eq_48(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_86(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let value = (value.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                let _a: *const std_list_int__std_allocator_int__ =
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__));
                operator_eq_51(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_90(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    value: LvalueRef<Const<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> isize {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let value = (value.as_ptr() as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>);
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
pub unsafe fn lower_bound_133(
    __return: *mut RandomAccessIterator<CxxVector<i32>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let value = (value.as_ptr() as *const CxxVector<i32>);
    let mut n: isize = {
        temporary!(__tmp_473: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_474: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_473,
                Constructor::construct((&raw mut __tmp_473), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_474,
                Constructor::construct((&raw mut __tmp_474), ((last).bind_lvalue_const(),))
            );
            distance_123(
                ParameterObject::bind(&mut __tmp_473),
                ParameterObject::bind(&mut __tmp_474),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<CxxVector<i32>>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_103(LvalueRef::bind(&mut middle), (half as i64));
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_134(
    __return: *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let value = (value.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let mut n: isize = {
        temporary!(__tmp_475: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_476: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_475,
                Constructor::construct((&raw mut __tmp_475), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_476,
                Constructor::construct((&raw mut __tmp_476), ((last).bind_lvalue_const(),))
            );
            distance_124(
                ParameterObject::bind(&mut __tmp_475),
                ParameterObject::bind(&mut __tmp_476),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(
            middle,
            (RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
            |middle| Constructor::construct((middle), ((first).bind_lvalue_const(),))
        );
        advance_104(LvalueRef::bind(&mut middle), (half as i64));
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_135(
    __return: *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>,
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
    let mut n: isize = {
        temporary!(__tmp_477: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_478: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_477,
                Constructor::construct((&raw mut __tmp_477), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_478,
                Constructor::construct((&raw mut __tmp_478), ((last).bind_lvalue_const(),))
            );
            distance_125(
                ParameterObject::bind(&mut __tmp_477),
                ParameterObject::bind(&mut __tmp_478),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(
            middle,
            (RandomAccessIterator<(Vec<libc::c_char>, i32)>),
            |middle| Constructor::construct((middle), ((first).bind_lvalue_const(),))
        );
        advance_105(LvalueRef::bind(&mut middle), (half as i64));
        if LessThanComparable::is_less(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut (Vec<libc::c_char>, i32))
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_136(
    __return: *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>,
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
    let mut n: isize = {
        temporary!(__tmp_479: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_480: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_479,
                Constructor::construct((&raw mut __tmp_479), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_480,
                Constructor::construct((&raw mut __tmp_480), ((last).bind_lvalue_const(),))
            );
            distance_126(
                ParameterObject::bind(&mut __tmp_479),
                ParameterObject::bind(&mut __tmp_480),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(
            middle,
            (RandomAccessIterator<(i32, Vec<libc::c_char>)>),
            |middle| Constructor::construct((middle), ((first).bind_lvalue_const(),))
        );
        advance_106(LvalueRef::bind(&mut middle), (half as i64));
        if LessThanComparable::is_less(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut (i32, Vec<libc::c_char>))
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_137(
    __return: *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>,
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let value = (value.as_ptr() as *const [Vec<libc::c_char>; 2]);
    let mut n: isize = {
        temporary!(__tmp_481: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_482: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_481,
                Constructor::construct((&raw mut __tmp_481), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_482,
                Constructor::construct((&raw mut __tmp_482), ((last).bind_lvalue_const(),))
            );
            distance_127(
                ParameterObject::bind(&mut __tmp_481),
                ParameterObject::bind(&mut __tmp_482),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(
            middle,
            (RandomAccessIterator<[Vec<libc::c_char>; 2]>),
            |middle| Constructor::construct((middle), ((first).bind_lvalue_const(),))
        );
        advance_107(LvalueRef::bind(&mut middle), (half as i64));
        if is_lt(array_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut [Vec<libc::c_char>; 2])
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_138(
    __return: *mut RandomAccessIterator<[i32; 2]>,
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let value = (value.as_ptr() as *const [i32; 2]);
    let mut n: isize = {
        temporary!(__tmp_483: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_484: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_483,
                Constructor::construct((&raw mut __tmp_483), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_484,
                Constructor::construct((&raw mut __tmp_484), ((last).bind_lvalue_const(),))
            );
            distance_128(
                ParameterObject::bind(&mut __tmp_483),
                ParameterObject::bind(&mut __tmp_484),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<[i32; 2]>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_108(LvalueRef::bind(&mut middle), (half as i64));
        if is_lt(array_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut [i32; 2])
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_139(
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
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let value = (value.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let mut n: isize = {
        temporary!(__tmp_485: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_486: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_485,
                Constructor::construct((&raw mut __tmp_485), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_486,
                Constructor::construct((&raw mut __tmp_486), ((last).bind_lvalue_const(),))
            );
            distance_129(
                ParameterObject::bind(&mut __tmp_485),
                ParameterObject::bind(&mut __tmp_486),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), |middle| Constructor::construct((middle), ((first ).bind_lvalue_const(),)) );
        advance_109(LvalueRef::bind(&mut middle), (half as i64));
        if libcc2rs::is_lt(
            ({
                let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                operator_cmp_16(LvalueRef::bind(_a), LvalueRef::bind(value))
            }),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_140(
    __return: *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let value = (value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut n: isize = {
        temporary!(__tmp_487: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_488: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_487,
                Constructor::construct((&raw mut __tmp_487), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_488,
                Constructor::construct((&raw mut __tmp_488), ((last).bind_lvalue_const(),))
            );
            distance_130(
                ParameterObject::bind(&mut __tmp_487),
                ParameterObject::bind(&mut __tmp_488),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |middle| Constructor::construct((middle), ((first ).bind_lvalue_const(),)) );
        advance_110(LvalueRef::bind(&mut middle), (half as i64));
        if libcc2rs::is_lt(
            ({
                let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(value))
            }),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_141(
    __return: *mut RandomAccessIterator<std_list_int__std_allocator_int__>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let value = (value.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut n: isize = {
        temporary!(__tmp_489: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_490: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_489,
                Constructor::construct((&raw mut __tmp_489), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_490,
                Constructor::construct((&raw mut __tmp_490), ((last).bind_lvalue_const(),))
            );
            distance_131(
                ParameterObject::bind(&mut __tmp_489),
                ParameterObject::bind(&mut __tmp_490),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(
            middle,
            (RandomAccessIterator<std_list_int__std_allocator_int__>),
            |middle| Constructor::construct((middle), ((first).bind_lvalue_const(),))
        );
        advance_111(LvalueRef::bind(&mut middle), (half as i64));
        if libcc2rs::is_lt(
            ({
                let _a: *const std_list_int__std_allocator_int__ =
                    &(*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__));
                operator_cmp_52(LvalueRef::bind(_a), LvalueRef::bind(value))
            }),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_142(
    __return: *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    value: LvalueRef<Const<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let value = (value.as_ptr() as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>);
    let mut n: isize = {
        temporary!(__tmp_491: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_492: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_491,
                Constructor::construct((&raw mut __tmp_491), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_492,
                Constructor::construct((&raw mut __tmp_492), ((last).bind_lvalue_const(),))
            );
            distance_132(
                ParameterObject::bind(&mut __tmp_491),
                ParameterObject::bind(&mut __tmp_492),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(
            middle,
            (RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>),
            |middle| Constructor::construct((middle), ((first).bind_lvalue_const(),))
        );
        advance_112(LvalueRef::bind(&mut middle), (half as i64));
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>)
                .bind_lvalue_const(),
            (value).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn binary_search_56(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let value = (value.as_ptr() as *const CxxVector<i32>);
    object!(it, (RandomAccessIterator<CxxVector<i32>>), |it| {
        temporary!(__tmp_493: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_494: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_493,
                Constructor::construct((&raw mut __tmp_493), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_494,
                Constructor::construct((&raw mut __tmp_494), ((last).bind_lvalue_const(),))
            );
            lower_bound_133(
                it,
                ParameterObject::bind(&mut __tmp_493),
                ParameterObject::bind(&mut __tmp_494),
                LvalueRef::bind(value),
            )
        })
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
pub unsafe fn binary_search_60(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let value = (value.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    object!(
        it,
        (RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
        |it| {
            temporary!(__tmp_495: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
            temporary!(__tmp_496: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_495,
                    Constructor::construct((&raw mut __tmp_495), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_496,
                    Constructor::construct((&raw mut __tmp_496), ((last).bind_lvalue_const(),))
                );
                lower_bound_134(
                    it,
                    ParameterObject::bind(&mut __tmp_495),
                    ParameterObject::bind(&mut __tmp_496),
                    LvalueRef::bind(value),
                )
            })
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
pub unsafe fn binary_search_64(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
    object!(it, (RandomAccessIterator<(Vec<libc::c_char>, i32)>), |it| {
        temporary!(__tmp_497: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_498: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_497,
                Constructor::construct((&raw mut __tmp_497), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_498,
                Constructor::construct((&raw mut __tmp_498), ((last).bind_lvalue_const(),))
            );
            lower_bound_135(
                it,
                ParameterObject::bind(&mut __tmp_497),
                ParameterObject::bind(&mut __tmp_498),
                LvalueRef::bind(value),
            )
        })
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
pub unsafe fn binary_search_68(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
    object!(it, (RandomAccessIterator<(i32, Vec<libc::c_char>)>), |it| {
        temporary!(__tmp_499: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_500: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_499,
                Constructor::construct((&raw mut __tmp_499), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_500,
                Constructor::construct((&raw mut __tmp_500), ((last).bind_lvalue_const(),))
            );
            lower_bound_136(
                it,
                ParameterObject::bind(&mut __tmp_499),
                ParameterObject::bind(&mut __tmp_500),
                LvalueRef::bind(value),
            )
        })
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
pub unsafe fn binary_search_72(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let value = (value.as_ptr() as *const [Vec<libc::c_char>; 2]);
    object!(it, (RandomAccessIterator<[Vec<libc::c_char>; 2]>), |it| {
        temporary!(__tmp_501: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_502: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_501,
                Constructor::construct((&raw mut __tmp_501), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_502,
                Constructor::construct((&raw mut __tmp_502), ((last).bind_lvalue_const(),))
            );
            lower_bound_137(
                it,
                ParameterObject::bind(&mut __tmp_501),
                ParameterObject::bind(&mut __tmp_502),
                LvalueRef::bind(value),
            )
        })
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
pub unsafe fn binary_search_76(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let value = (value.as_ptr() as *const [i32; 2]);
    object!(it, (RandomAccessIterator<[i32; 2]>), |it| {
        temporary!(__tmp_503: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_504: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_503,
                Constructor::construct((&raw mut __tmp_503), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_504,
                Constructor::construct((&raw mut __tmp_504), ((last).bind_lvalue_const(),))
            );
            lower_bound_138(
                it,
                ParameterObject::bind(&mut __tmp_503),
                ParameterObject::bind(&mut __tmp_504),
                LvalueRef::bind(value),
            )
        })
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
pub unsafe fn binary_search_80(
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
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let value = (value.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    object!(
        it,
        (
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >
        ),
        |it| {
            temporary!(__tmp_505: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
            temporary!(__tmp_506: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_505,
                    Constructor::construct((&raw mut __tmp_505), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_506,
                    Constructor::construct((&raw mut __tmp_506), ((last).bind_lvalue_const(),))
                );
                lower_bound_139(
                    it,
                    ParameterObject::bind(&mut __tmp_505),
                    ParameterObject::bind(&mut __tmp_506),
                    LvalueRef::bind(value),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = value ;
            operator_cmp_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ) , )
        }),
    )));
}
pub unsafe fn binary_search_84(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let value = (value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    object!(it, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |it| { temporary!(__tmp_507: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());temporary!(__tmp_508: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());( { temporary!(__tmp_507, Constructor::construct((&raw mut __tmp_507), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_508, Constructor::construct((&raw mut __tmp_508), ((last ).bind_lvalue_const(),)) ); lower_bound_140 ( it , ParameterObject::bind(& mut __tmp_507) , ParameterObject::bind(& mut __tmp_508) , LvalueRef ::bind ( value ) , ) } )  });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = value ;
            operator_cmp_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ) , )
        }),
    )));
}
pub unsafe fn binary_search_88(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let value = (value.as_ptr() as *const std_list_int__std_allocator_int__);
    object!(
        it,
        (RandomAccessIterator<std_list_int__std_allocator_int__>),
        |it| {
            temporary!(__tmp_509: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
            temporary!(__tmp_510: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_509,
                    Constructor::construct((&raw mut __tmp_509), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_510,
                    Constructor::construct((&raw mut __tmp_510), ((last).bind_lvalue_const(),))
                );
                lower_bound_141(
                    it,
                    ParameterObject::bind(&mut __tmp_509),
                    ParameterObject::bind(&mut __tmp_510),
                    LvalueRef::bind(value),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            let _a: *const std_list_int__std_allocator_int__ = value;
            operator_cmp_52(
                LvalueRef::bind(_a),
                LvalueRef::bind(
                    &(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__)),
                ),
            )
        }),
    )));
}
pub unsafe fn binary_search_92(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    value: LvalueRef<Const<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> bool {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let value = (value.as_ptr() as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>);
    object!(
        it,
        (RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>),
        |it| {
            temporary!(__tmp_511: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
            temporary!(__tmp_512: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_511,
                    Constructor::construct((&raw mut __tmp_511), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_512,
                    Constructor::construct((&raw mut __tmp_512), ((last).bind_lvalue_const(),))
                );
                lower_bound_142(
                    it,
                    ParameterObject::bind(&mut __tmp_511),
                    ParameterObject::bind(&mut __tmp_512),
                    LvalueRef::bind(value),
                )
            })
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
pub unsafe fn min_element_55(
    __return: *mut RandomAccessIterator<CxxVector<i32>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<CxxVector<i32>>), |result| {
        Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_59(
    __return: *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_63(
    __return: *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>,
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<(Vec<libc::c_char>, i32)>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_67(
    __return: *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>,
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<(i32, Vec<libc::c_char>)>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_71(
    __return: *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>,
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<[Vec<libc::c_char>; 2]>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_75(
    __return: *mut RandomAccessIterator<[i32; 2]>,
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<[i32; 2]>), |result| {
        Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_79(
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
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >
        ),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                    let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((& mut result ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                    operator_cmp_16(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_83(
    __return: *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |result| Constructor::construct((result), ((first ).bind_lvalue_const(),)) );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                    let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((& mut result ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                    operator_cmp_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_87(
    __return: *mut RandomAccessIterator<std_list_int__std_allocator_int__>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<std_list_int__std_allocator_int__>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    let _a: *const std_list_int__std_allocator_int__ =
                        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut std_list_int__std_allocator_int__));
                    let _b: *const std_list_int__std_allocator_int__ =
                        &(*((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                            as *mut std_list_int__std_allocator_int__));
                    operator_cmp_52(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_91(
    __return: *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(libcc2rs::is_lt(
            ({
                let _a: *const Self = a;
                operator_cmp_16(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            ({
                let _a: *const Self = a;
                operator_cmp_16(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = (lhs.as_ptr() as *mut Self);
        let rhs = (rhs.as_ptr() as *mut Self);
        LvalueRef::bind(&mut (*((assign!((*lhs) = (*rhs))).as_ptr() as *mut Self)))
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *mut Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); let b = (b.as_ptr() as *mut Self ); __return .write ( libcc2rs::is_lt((( { let _a: *const Self  = a ; operator_cmp_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) )) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( libcc2rs::is_lt((( { let _a: *const Self  = a ; operator_cmp_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) )) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); let b = (b.as_ptr() as *mut Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl AssignableFrom<LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn assign_from ( lhs: LvalueRef<Self >, rhs: LvalueRef<Self >, ) -> LvalueRef<Self > { let lhs = (lhs.as_ptr() as *mut Self ); let rhs = (rhs.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((assign!(( * lhs )  = ( * rhs ) ) ).as_ptr() as *mut Self ) ) ) } }
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_51(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(libcc2rs::is_lt(
            ({
                let _a: *const Self = a;
                operator_cmp_52(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            ({
                let _a: *const Self = a;
                operator_cmp_52(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *mut Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_51(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>> for std_list_int__std_allocator_int__ {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = (lhs.as_ptr() as *mut Self);
        let rhs = (rhs.as_ptr() as *mut Self);
        LvalueRef::bind(&mut (*((assign!((*lhs) = (*rhs))).as_ptr() as *mut Self)))
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(__return, LvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_list_int__std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_list_int__std_allocator_int__::constructor_7(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_5(__return, RvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_list_int__std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_list_int__std_allocator_int__::constructor_9(__return, RvalueRef::bind(args));
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut value_0);
}
