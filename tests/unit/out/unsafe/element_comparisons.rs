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
pub unsafe fn __cpp2rust_equal_0(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut i : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
    let mut j : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
    'loop_: while {
        temporary!(__tmp_0: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_0 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_0))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_1 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_1))
        }))
    } {
        if ! ( ( (&( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) ) ) { return false ;
}
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut i ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut j ) , ) ;
    }
    return {
        temporary!(__tmp_2: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_2 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_3 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })
    };
}
pub unsafe fn __cpp2rust_equal_2(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_4: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_4 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        })) && (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_5 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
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
        temporary!(__tmp_6: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_6 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_7 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        })
    };
}
pub unsafe fn __cpp2rust_three_way_4(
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
pub unsafe fn __cpp2rust_three_way_5(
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
pub unsafe fn __cpp2rust_compare_6(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut i : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
    let mut j : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
    'loop_: while {
        temporary!(__tmp_8: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_8 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        })) && (!({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
            temporary!(__tmp_9 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
        }))
    } {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const Vec<libc::c_char>  = & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
            let _b: *const Vec<libc::c_char>  = & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
            __cpp2rust_three_way_4(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut i ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut j ) , ) ;
    }
    return if {
        temporary!(__tmp_10: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & i ;
            temporary!(__tmp_10 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
        })
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_11: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & j ;
                temporary!(__tmp_11 = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * b ) ) , ) );
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
            })
        } {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
}
pub unsafe fn __cpp2rust_compare_7(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_12: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_12 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_12))
        })) && (!({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_13 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_13))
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
            __cpp2rust_three_way_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return if {
        temporary!(__tmp_14: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_14 =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_14))
        })
    } {
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if {
            temporary!(__tmp_15: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
                temporary!(
                    __tmp_15 = std_list_int__std_allocator_int__::end_20(LvalueRef::bind(
                        &raw const (*b)
                    ),)
                );
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_15))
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
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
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
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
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
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); ( { let _first: *const Vec<libc::c_char>  = (( * values ) ).begin() ; let _last: *const Vec<libc::c_char>  = (( * values ) ).end() ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_63_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_6(this: *mut Self, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); ( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7(this: *mut Self, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( * this ) . size_ ;
} pub unsafe fn operator_index_34 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn push_back_42 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , (Box::leak(Box::new((( * value ) ).clone() )) as *mut Vec<libc::c_char> ) , ) ;
} pub unsafe fn pop_back ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * this ) . size_ .prefix_dec() ;
{ let __p = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { let __p = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); swap((& mut ( * this ) . slots_ ).bind_lvalue(), (& mut ( * other ) . slots_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . capacity_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . first_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . first_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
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
} pub unsafe fn assign_12_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( ( assigned ) < ( ( * this ) . size_ ) ) ) && ( ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) ) { match ((((std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_34 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_16, __tmp_17,) => { {( * __tmp_16 ) = ((( * __tmp_17 ) ).clone()) ;
} } } ;
assigned .prefix_inc() ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} 'loop_: while ( ( ( * this ) . size_ ) > ( assigned ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this ) , ) ;
} std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
} unsafe fn __append_63_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( first ) != ( last ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_42 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
first .prefix_inc() ;
} } unsafe fn __append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_42 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { ( { let _first: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_12_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( this ) != ( ( other ) ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn operator_eq_8(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    return ( ( ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * a ) ) , ) ) == ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const ( * b ) ) , ) ) ) ) && ( __cpp2rust_equal_0 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_cmp_9(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    return __cpp2rust_compare_6(LvalueRef::bind(a), LvalueRef::bind(b));
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: *const [ libc::c_char ; 2] , rest: RvalueRef<i32 >, ) { let rest = (rest.as_ptr() as *mut i32 ); std___cpp2rust_tuple_elements_1__int_::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write({ let mut __tmp_18 = { ( * first ) .as_ptr()  }; std::slice::from_raw_parts((__tmp_18 ), (0..).take_while(|&i| *(__tmp_18 ).add(i) != 0).count() + 1).to_vec() } ); } }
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
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).element).write(std::mem::replace((&mut ( * _a0 ) . element ), vec![0]) ); } }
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
pub static mut value_10: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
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
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_13(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_14(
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
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_5(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__swap_21_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
    }
    unsafe fn __assign_19_class_std_basic_string_char__int_0_1(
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
                (((__cpp2rust_element_11(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((__cpp2rust_element_13(LvalueRef::bind(&(*other).__elements))).as_ptr()
                    as *const Vec<libc::c_char>) as *const Vec<libc::c_char>),
            ) {
                (__tmp_19, __tmp_20) => {
                    (*__tmp_19) = ((*__tmp_20).clone());
                }
            };
            (*((__cpp2rust_element_12(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_14(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const i32))
        };
    }
    unsafe fn __assign_moved_20_class_std_basic_string_char__int_0_1(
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
                (((__cpp2rust_element_11(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((__cpp2rust_element_11(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            ) {
                (__tmp_21, __tmp_22) => {
                    (*__tmp_21) = std::mem::replace((&mut (*__tmp_22)), vec![0]);
                }
            };
            (*((__cpp2rust_element_12(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_12(LvalueRef::bind(&mut (*other).__elements.__base)))
                    .as_ptr() as *mut i32))
        };
    }
    unsafe fn __swap_21_0_1(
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
                ((__cpp2rust_element_11(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>)
                    .bind_lvalue(),
                ((__cpp2rust_element_11(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>)
                    .bind_lvalue(),
            );
            swap(
                ((__cpp2rust_element_12(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_12(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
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
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_19_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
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
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_moved_20_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_15(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let t = (t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(
        ((__cpp2rust_element_13(LvalueRef::bind(&(*t).__elements))).as_ptr()
            as *const Vec<libc::c_char>),
    );
}
pub unsafe fn get_16(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(
        ((__cpp2rust_element_14(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn __cpp2rust_tuple_equal_17(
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
        return ((&(*((get_15(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>)))
            == (&(*((get_15(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>))))
            && (__cpp2rust_tuple_equal_18(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_18(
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
        return ((*((get_16(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((get_16(LvalueRef::bind(b))).as_ptr() as *const i32)))
            && (__cpp2rust_tuple_equal_19(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_19(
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
pub unsafe fn operator_eq_20(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return __cpp2rust_tuple_equal_17(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_element_order_21(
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
pub unsafe fn __cpp2rust_element_order_22(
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
pub unsafe fn __cpp2rust_tuple_order_23(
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
                ((get_15(LvalueRef::bind(a))).as_ptr() as *const Vec<libc::c_char>);
            let _b: *const Vec<libc::c_char> =
                ((get_15(LvalueRef::bind(b))).as_ptr() as *const Vec<libc::c_char>);
            __cpp2rust_element_order_21(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_24(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_24(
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
            let _a: *const i32 = ((get_16(LvalueRef::bind(a))).as_ptr() as *const i32);
            let _b: *const i32 = ((get_16(LvalueRef::bind(b))).as_ptr() as *const i32);
            __cpp2rust_element_order_22(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_25(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_25(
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
pub unsafe fn operator_cmp_26(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return __cpp2rust_tuple_order_23(LvalueRef::bind(a), LvalueRef::bind(b));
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
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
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
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_27(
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
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_5(this: *mut Self, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_23: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_23 =
                                std_list_int__std_allocator_int__::end_19(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_49_const_int_ptr_0(
                    LvalueRef::bind(this),
                    _position,
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn constructor_6(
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
                                std_list_int__std_allocator_int__::end_19(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::insert_49_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , _first , _last , )
            })
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (*other).end_ = (Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_16(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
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
    pub unsafe fn begin_17(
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
    pub unsafe fn end_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn end_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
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
    pub unsafe fn erase_51(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        {
            let __p = std_list_int__std_allocator_int__::__unlink(
                LvalueRef::bind(this),
                position.__link_,
            );
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_52(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_26: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_25: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_25,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __tmp_25,
                            LvalueRef::bind(temporary!(
                                __tmp_26 = std_list_int__std_allocator_int__::erase_51(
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
            {
                let __p = (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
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
    pub unsafe fn assign_12_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_16(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_27: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            (!({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_27 = std_list_int__std_allocator_int__::end_19(LvalueRef::bind(this),)
                );
                operator_eq_27(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_27))
            })) && (!({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&last))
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
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_28: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_28 = std_list_int__std_allocator_int__::end_19(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::erase_52(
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
                temporary!(__tmp_29: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _position: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_29 = std_list_int__std_allocator_int__::end_19(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::insert_49_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , first , last , )
                })
            };
        }
    }
    pub unsafe fn insert_49_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ((first) != (last)) {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this),
                position.__link_,
                (base_ptr!(
                    {
                        let __p: *mut std___cpp2rust_list_node_int_ =
                            Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
                        std___cpp2rust_list_node_int_::constructor_1_1(
                            __p,
                            LvalueRef::bind(&(*first)),
                        );
                        __p
                    },
                    __base
                ) as *mut std___cpp2rust_list_link),
            );
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    pub unsafe fn insert_49_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this),
                position.__link_,
                (base_ptr!(
                    {
                        let __p: *mut std___cpp2rust_list_node_int_ =
                            Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
                        std___cpp2rust_list_node_int_::constructor_1_1(
                            __p,
                            LvalueRef::bind(
                                &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                                    LvalueRef::bind(&raw const first),
                                ))
                                .as_ptr() as *const i32)),
                            ),
                        );
                        __p
                    },
                    __base
                ) as *mut std___cpp2rust_list_link),
            );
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
            ({
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::assign_12_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _first , _last , )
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
            std_list_int__std_allocator_int__::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_28(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    return ((std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*a))))
        == (std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*b)))))
        && (__cpp2rust_equal_2(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_cmp_29(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_list_int__std_allocator_int__);
    let b = (b.as_ptr() as *const std_list_int__std_allocator_int__);
    return __cpp2rust_compare_7(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn run_30(v: ParameterObject<CxxVector<CxxVector<i32>>>) {
    let v = (v.as_ptr() as *mut CxxVector<CxxVector<i32>>);
    object!(x, (CxxVector<i32>), |x| Constructor::construct(
        (x),
        ((&mut *(*v).element((1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_34: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_31 = {
                ((match (
                    (temporary!(__tmp_33, {
                        let __it = (temporary!(__tmp_34 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_35 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_33), (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<CxxVector<i32>>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<CxxVector<i32>>),
                ) {
                    (__tmp_32, __tmp_36) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_32).bind_lvalue_const(),
                            (__tmp_36).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_31));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_30,) => {
                (*__tmp_30).put(
                    (({
                        temporary!(__tmp_37 = (*v).begin());
                        temporary!(__tmp_38 = (*v).end());
                        count_31(
                            ParameterObject::bind(&mut __tmp_37),
                            ParameterObject::bind(&mut __tmp_38),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_43: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_40 = {
                ((match (
                    (temporary!(__tmp_42, {
                        let __it = (temporary!(__tmp_43 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_44 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_42), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_42).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_42).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<CxxVector<i32>>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<CxxVector<i32>>),
                ) {
                    (__tmp_41, __tmp_45) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_41).bind_lvalue_const(),
                            (__tmp_45).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_40));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_39,) => {
                (*__tmp_39).put(
                    ((match (
                        (temporary!(
                            __tmp_47,
                            ({
                                temporary!(__tmp_48 = (*v).begin());
                                temporary!(__tmp_49 = (*v).end());
                                min_element_32(
                                    &raw mut __tmp_47,
                                    ParameterObject::bind(&mut __tmp_48),
                                    ParameterObject::bind(&mut __tmp_49),
                                )
                            })
                        ) as *const RandomAccessIterator<CxxVector<i32>>),
                        (temporary!(__tmp_51 = (*v).begin())
                            as *const RandomAccessIterator<CxxVector<i32>>),
                    ) {
                        (__tmp_46, __tmp_50) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_46).bind_lvalue_const(),
                                (__tmp_50).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_55 = {
            (is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_55));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_54,) => {
            (*__tmp_54).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_54)
        }
    } as *mut Stream),)
    {
        (__tmp_53,) => {
            (*__tmp_53).put(
                (is_gteq(CxxVector::compare_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_53)
        }
    } as *mut Stream),)
    {
        (__tmp_52,) => {
            (*__tmp_52).put(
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
        temporary!(__tmp_56: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_57: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_56 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_57 = (*v).end()))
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
        temporary!(__tmp_60: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_61: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_58,
                Constructor::construct(
                    (&raw mut __tmp_58),
                    ((temporary!(__tmp_59, {
                        let __it = (temporary!(__tmp_60 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_61 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_59), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_59),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_59).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_59).bind_lvalue(),
                                    );
                                    <CxxVector<i32> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_59).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_59).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_62,
                Constructor::construct(
                    (&raw mut __tmp_62),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_65: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_66: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_64,) => {
                    (*__tmp_64).put(
                        ({
                            temporary!(__tmp_65 = (*v).begin());
                            temporary!(__tmp_66 = (*v).end());
                            binary_search_33(
                                ParameterObject::bind(&mut __tmp_65),
                                ParameterObject::bind(&mut __tmp_66),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_64)
                }
            } as *mut Stream),)
            {
                (__tmp_63,) => {
                    (*__tmp_63).put(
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
pub unsafe fn run_34(v: ParameterObject<CxxVector<CxxVector<Vec<libc::c_char>>>>) {
    let v = (v.as_ptr() as *mut CxxVector<CxxVector<Vec<libc::c_char>>>);
    object!(x, (CxxVector<Vec<libc::c_char>>), |x| {
        Constructor::construct((x), ((&mut *(*v).element((1_usize))).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_71: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_70: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_68 = {
                ((match (
                    (temporary!(__tmp_70, {
                        let __it = (temporary!(__tmp_71 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_72 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_70), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                ) {
                    (__tmp_69, __tmp_73) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_69).bind_lvalue_const(),
                            (__tmp_73).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_68));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_67,) => {
                (*__tmp_67).put(
                    (({
                        temporary!(__tmp_74 = (*v).begin());
                        temporary!(__tmp_75 = (*v).end());
                        count_35(
                            ParameterObject::bind(&mut __tmp_74),
                            ParameterObject::bind(&mut __tmp_75),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_80: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_79: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_85: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_77 = {
                ((match (
                    (temporary!(__tmp_79, {
                        let __it = (temporary!(__tmp_80 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_81 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_79), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_79).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_79).bind_lvalue(),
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
                    (__tmp_78, __tmp_82) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_78).bind_lvalue_const(),
                            (__tmp_82).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_77));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_76,) => {
                (*__tmp_76).put(
                    ((match (
                        (temporary!(
                            __tmp_84,
                            ({
                                temporary!(__tmp_85 = (*v).begin());
                                temporary!(__tmp_86 = (*v).end());
                                min_element_36(
                                    &raw mut __tmp_84,
                                    ParameterObject::bind(&mut __tmp_85),
                                    ParameterObject::bind(&mut __tmp_86),
                                )
                            })
                        )
                            as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                        (temporary!(__tmp_88 = (*v).begin())
                            as *const RandomAccessIterator<CxxVector<Vec<libc::c_char>>>),
                    ) {
                        (__tmp_83, __tmp_87) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_83).bind_lvalue_const(),
                                (__tmp_87).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_92 = {
            (is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_92));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_91,) => {
            (*__tmp_91).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_91)
        }
    } as *mut Stream),)
    {
        (__tmp_90,) => {
            (*__tmp_90).put(
                (is_gteq(CxxVector::compare_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_90)
        }
    } as *mut Stream),)
    {
        (__tmp_89,) => {
            (*__tmp_89).put(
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
        temporary!(__tmp_93: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_94: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_93 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_94 = (*v).end()))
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
        temporary!(__tmp_97: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_99: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_95, Constructor::construct((&raw mut __tmp_95), ((temporary!(__tmp_96, {let __it = (temporary!(__tmp_97 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_98 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_96), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_96), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_96).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_96).bind_lvalue()); <CxxVector<Vec<libc::c_char>>  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_96).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_96).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_99, Constructor::construct((&raw mut __tmp_99), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_102: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_103: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_101,) => {
                    (*__tmp_101).put(
                        ({
                            temporary!(__tmp_102 = (*v).begin());
                            temporary!(__tmp_103 = (*v).end());
                            binary_search_37(
                                ParameterObject::bind(&mut __tmp_102),
                                ParameterObject::bind(&mut __tmp_103),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_101)
                }
            } as *mut Stream),)
            {
                (__tmp_100,) => {
                    (*__tmp_100).put(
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
pub unsafe fn run_38(v: ParameterObject<CxxVector<(Vec<libc::c_char>, i32)>>) {
    let v = (v.as_ptr() as *mut CxxVector<(Vec<libc::c_char>, i32)>);
    object!(x, ((Vec<libc::c_char>, i32)), |x| Constructor::construct(
        (x),
        ((&mut *(*v).element((1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_108: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_109: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_107: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_111: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_112: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_105 = {
                ((match (
                    (temporary!(__tmp_107, {
                        let __it = (temporary!(__tmp_108 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_109 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_107), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                ) {
                    (__tmp_106, __tmp_110) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_106).bind_lvalue_const(),
                            (__tmp_110).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_105));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_104,) => {
                (*__tmp_104).put(
                    (({
                        temporary!(__tmp_111 = (*v).begin());
                        temporary!(__tmp_112 = (*v).end());
                        count_39(
                            ParameterObject::bind(&mut __tmp_111),
                            ParameterObject::bind(&mut __tmp_112),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_117: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_118: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_116: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_122: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_123: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_121: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_125: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_114 = {
                ((match (
                    (temporary!(__tmp_116, {
                        let __it = (temporary!(__tmp_117 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_118 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_116), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_116).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_116).bind_lvalue(),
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
                    (__tmp_115, __tmp_119) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_115).bind_lvalue_const(),
                            (__tmp_119).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_114));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_113,) => {
                (*__tmp_113).put(
                    ((match (
                        (temporary!(
                            __tmp_121,
                            ({
                                temporary!(__tmp_122 = (*v).begin());
                                temporary!(__tmp_123 = (*v).end());
                                min_element_40(
                                    &raw mut __tmp_121,
                                    ParameterObject::bind(&mut __tmp_122),
                                    ParameterObject::bind(&mut __tmp_123),
                                )
                            })
                        )
                            as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                        (temporary!(__tmp_125 = (*v).begin())
                            as *const RandomAccessIterator<(Vec<libc::c_char>, i32)>),
                    ) {
                        (__tmp_120, __tmp_124) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_120).bind_lvalue_const(),
                                (__tmp_124).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_129 = {
            (LessThanComparable::is_less(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_129));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_128,) => {
            (*__tmp_128).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_128)
        }
    } as *mut Stream),)
    {
        (__tmp_127,) => {
            (*__tmp_127).put(
                (!LessThanComparable::is_less(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_127)
        }
    } as *mut Stream),)
    {
        (__tmp_126,) => {
            (*__tmp_126).put(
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
        temporary!(__tmp_130: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_131: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_130 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_131 = (*v).end()))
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
        temporary!(__tmp_134: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_135: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_133: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_132: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_136: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_132,
                Constructor::construct(
                    (&raw mut __tmp_132),
                    ((temporary!(__tmp_133, {
                        let __it = (temporary!(__tmp_134 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_135 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_133), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_133),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_133).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_133).bind_lvalue(),
                                    );
                                    <(Vec<libc::c_char>, i32) as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_133).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_133).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_136,
                Constructor::construct(
                    (&raw mut __tmp_136),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_139: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_140: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_138,) => {
                    (*__tmp_138).put(
                        ({
                            temporary!(__tmp_139 = (*v).begin());
                            temporary!(__tmp_140 = (*v).end());
                            binary_search_41(
                                ParameterObject::bind(&mut __tmp_139),
                                ParameterObject::bind(&mut __tmp_140),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_138)
                }
            } as *mut Stream),)
            {
                (__tmp_137,) => {
                    (*__tmp_137).put(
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
pub unsafe fn run_42(v: ParameterObject<CxxVector<(i32, Vec<libc::c_char>)>>) {
    let v = (v.as_ptr() as *mut CxxVector<(i32, Vec<libc::c_char>)>);
    object!(x, ((i32, Vec<libc::c_char>)), |x| Constructor::construct(
        (x),
        ((&mut *(*v).element((1_usize))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_145: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_146: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_144: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_148: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_149: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_142 = {
                ((match (
                    (temporary!(__tmp_144, {
                        let __it = (temporary!(__tmp_145 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_146 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_144), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                ) {
                    (__tmp_143, __tmp_147) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_143).bind_lvalue_const(),
                            (__tmp_147).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_142));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_141,) => {
                (*__tmp_141).put(
                    (({
                        temporary!(__tmp_148 = (*v).begin());
                        temporary!(__tmp_149 = (*v).end());
                        count_43(
                            ParameterObject::bind(&mut __tmp_148),
                            ParameterObject::bind(&mut __tmp_149),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_154: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_155: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_153: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_159: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_160: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_158: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_162: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_151 = {
                ((match (
                    (temporary!(__tmp_153, {
                        let __it = (temporary!(__tmp_154 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_155 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_153), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_153).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_153).bind_lvalue(),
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
                    (__tmp_152, __tmp_156) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_152).bind_lvalue_const(),
                            (__tmp_156).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_151));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_150,) => {
                (*__tmp_150).put(
                    ((match (
                        (temporary!(
                            __tmp_158,
                            ({
                                temporary!(__tmp_159 = (*v).begin());
                                temporary!(__tmp_160 = (*v).end());
                                min_element_44(
                                    &raw mut __tmp_158,
                                    ParameterObject::bind(&mut __tmp_159),
                                    ParameterObject::bind(&mut __tmp_160),
                                )
                            })
                        )
                            as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                        (temporary!(__tmp_162 = (*v).begin())
                            as *const RandomAccessIterator<(i32, Vec<libc::c_char>)>),
                    ) {
                        (__tmp_157, __tmp_161) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_157).bind_lvalue_const(),
                                (__tmp_161).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_166 = {
            (LessThanComparable::is_less(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_166));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_165,) => {
            (*__tmp_165).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_165)
        }
    } as *mut Stream),)
    {
        (__tmp_164,) => {
            (*__tmp_164).put(
                (!LessThanComparable::is_less(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_164)
        }
    } as *mut Stream),)
    {
        (__tmp_163,) => {
            (*__tmp_163).put(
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
        temporary!(__tmp_167: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_168: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_167 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_168 = (*v).end()))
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
        temporary!(__tmp_171: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_172: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_170: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_169: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_173: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_169,
                Constructor::construct(
                    (&raw mut __tmp_169),
                    ((temporary!(__tmp_170, {
                        let __it = (temporary!(__tmp_171 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_172 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_170), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_170),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_170).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_170).bind_lvalue(),
                                    );
                                    <(i32, Vec<libc::c_char>) as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_170).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_170).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_173,
                Constructor::construct(
                    (&raw mut __tmp_173),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_176: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_177: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_175,) => {
                    (*__tmp_175).put(
                        ({
                            temporary!(__tmp_176 = (*v).begin());
                            temporary!(__tmp_177 = (*v).end());
                            binary_search_45(
                                ParameterObject::bind(&mut __tmp_176),
                                ParameterObject::bind(&mut __tmp_177),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_175)
                }
            } as *mut Stream),)
            {
                (__tmp_174,) => {
                    (*__tmp_174).put(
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
pub unsafe fn run_46(v: ParameterObject<CxxVector<[Vec<libc::c_char>; 2]>>) {
    let v = (v.as_ptr() as *mut CxxVector<[Vec<libc::c_char>; 2]>);
    object!(x, ([Vec<libc::c_char>; 2]), |x| Constructor::construct(
        (x),
        ((&raw const *(&mut *(*v).element((1_usize)))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_182: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_183: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_181: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_185: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_186: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_179 = {
                ((match (
                    (temporary!(__tmp_181, {
                        let __it = (temporary!(__tmp_182 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_183 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_181), (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                ) {
                    (__tmp_180, __tmp_184) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_180).bind_lvalue_const(),
                            (__tmp_184).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_179));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_178,) => {
                (*__tmp_178).put(
                    (({
                        temporary!(__tmp_185 = (*v).begin());
                        temporary!(__tmp_186 = (*v).end());
                        count_47(
                            ParameterObject::bind(&mut __tmp_185),
                            ParameterObject::bind(&mut __tmp_186),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_191: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_192: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_190: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_196: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_197: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_195: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_199: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_188 = {
                ((match (
                    (temporary!(__tmp_190, {
                        let __it = (temporary!(__tmp_191 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_192 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_190), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_190).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_190).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                ) {
                    (__tmp_189, __tmp_193) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_189).bind_lvalue_const(),
                            (__tmp_193).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_188));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_187,) => {
                (*__tmp_187).put(
                    ((match (
                        (temporary!(
                            __tmp_195,
                            ({
                                temporary!(__tmp_196 = (*v).begin());
                                temporary!(__tmp_197 = (*v).end());
                                min_element_48(
                                    &raw mut __tmp_195,
                                    ParameterObject::bind(&mut __tmp_196),
                                    ParameterObject::bind(&mut __tmp_197),
                                )
                            })
                        )
                            as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                        (temporary!(__tmp_199 = (*v).begin())
                            as *const RandomAccessIterator<[Vec<libc::c_char>; 2]>),
                    ) {
                        (__tmp_194, __tmp_198) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_194).bind_lvalue_const(),
                                (__tmp_198).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_203 = {
            (is_lt(array_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_203));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_202,) => {
            (*__tmp_202).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_202)
        }
    } as *mut Stream),)
    {
        (__tmp_201,) => {
            (*__tmp_201).put(
                (is_gteq(array_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_201)
        }
    } as *mut Stream),)
    {
        (__tmp_200,) => {
            (*__tmp_200).put(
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
        temporary!(__tmp_204: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_205: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_204 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_205 = (*v).end()))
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
        temporary!(__tmp_208: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_209: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_207: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_206: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_210: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_206,
                Constructor::construct(
                    (&raw mut __tmp_206),
                    ((temporary!(__tmp_207, {
                        let __it = (temporary!(__tmp_208 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_209 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_207), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_207),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_207).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_207).bind_lvalue(),
                                    );
                                    <[Vec<libc::c_char>; 2] as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_207).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_207).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_210,
                Constructor::construct(
                    (&raw mut __tmp_210),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_213: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_214: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_212,) => {
                    (*__tmp_212).put(
                        ({
                            temporary!(__tmp_213 = (*v).begin());
                            temporary!(__tmp_214 = (*v).end());
                            binary_search_49(
                                ParameterObject::bind(&mut __tmp_213),
                                ParameterObject::bind(&mut __tmp_214),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_212)
                }
            } as *mut Stream),)
            {
                (__tmp_211,) => {
                    (*__tmp_211).put(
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
pub unsafe fn run_50(v: ParameterObject<CxxVector<[i32; 2]>>) {
    let v = (v.as_ptr() as *mut CxxVector<[i32; 2]>);
    object!(x, ([i32; 2]), |x| Constructor::construct(
        (x),
        ((&raw const *(&mut *(*v).element((1_usize)))).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_219: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_220: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_218: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_222: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_223: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_216 = {
                ((match (
                    (temporary!(__tmp_218, {
                        let __it = (temporary!(__tmp_219 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_220 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_218), (__it.bind_rvalue(),));
                    }) as *const RandomAccessIterator<[i32; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[i32; 2]>),
                ) {
                    (__tmp_217, __tmp_221) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_217).bind_lvalue_const(),
                            (__tmp_221).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_216));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_215,) => {
                (*__tmp_215).put(
                    (({
                        temporary!(__tmp_222 = (*v).begin());
                        temporary!(__tmp_223 = (*v).end());
                        count_51(
                            ParameterObject::bind(&mut __tmp_222),
                            ParameterObject::bind(&mut __tmp_223),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_228: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_229: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_227: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_233: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_234: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_232: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_236: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_225 = {
                ((match (
                    (temporary!(__tmp_227, {
                        let __it = (temporary!(__tmp_228 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_229 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_227), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_227).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_227).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }) as *const RandomAccessIterator<[i32; 2]>),
                    (&mut ((*v).begin()) as *const RandomAccessIterator<[i32; 2]>),
                ) {
                    (__tmp_226, __tmp_230) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_226).bind_lvalue_const(),
                            (__tmp_230).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_225));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_224,) => {
                (*__tmp_224).put(
                    ((match (
                        (temporary!(
                            __tmp_232,
                            ({
                                temporary!(__tmp_233 = (*v).begin());
                                temporary!(__tmp_234 = (*v).end());
                                min_element_52(
                                    &raw mut __tmp_232,
                                    ParameterObject::bind(&mut __tmp_233),
                                    ParameterObject::bind(&mut __tmp_234),
                                )
                            })
                        ) as *const RandomAccessIterator<[i32; 2]>),
                        (temporary!(__tmp_236 = (*v).begin())
                            as *const RandomAccessIterator<[i32; 2]>),
                    ) {
                        (__tmp_231, __tmp_235) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_231).bind_lvalue_const(),
                                (__tmp_235).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_240 = {
            (is_lt(array_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_240));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_239,) => {
            (*__tmp_239).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_239)
        }
    } as *mut Stream),)
    {
        (__tmp_238,) => {
            (*__tmp_238).put(
                (is_gteq(array_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_238)
        }
    } as *mut Stream),)
    {
        (__tmp_237,) => {
            (*__tmp_237).put(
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
        temporary!(__tmp_241: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_242: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_241 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_242 = (*v).end()))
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
        temporary!(__tmp_245: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_246: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_244: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_243: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_247: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_243,
                Constructor::construct(
                    (&raw mut __tmp_243),
                    ((temporary!(__tmp_244, {
                        let __it = (temporary!(__tmp_245 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_246 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        if Cpp17EqualityComparable::is_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            Constructor::construct((&raw mut __tmp_244), (__last.bind_rvalue(),));
                        } else {
                            Constructor::construct(
                                (&raw mut __tmp_244),
                                (__it.bind_lvalue_const(),),
                            );
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        (&raw mut __tmp_244).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __tmp_244).bind_lvalue(),
                                    );
                                    <[i32; 2] as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            (&raw mut __tmp_244).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment((&raw mut __tmp_244).bind_lvalue());
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_247,
                Constructor::construct(
                    (&raw mut __tmp_247),
                    ((&mut ((*v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_250: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_251: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_249,) => {
                    (*__tmp_249).put(
                        ({
                            temporary!(__tmp_250 = (*v).begin());
                            temporary!(__tmp_251 = (*v).end());
                            binary_search_53(
                                ParameterObject::bind(&mut __tmp_250),
                                ParameterObject::bind(&mut __tmp_251),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_249)
                }
            } as *mut Stream),)
            {
                (__tmp_248,) => {
                    (*__tmp_248).put(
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
pub unsafe fn run_54(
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
        temporary!(__tmp_256: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_257: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_255: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_259: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_260: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_253 = {
                ( ( match ((temporary!(__tmp_255, {let __it = (temporary!(__tmp_256 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_257 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ((&x )).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct((&raw mut __tmp_255), (__it.bind_rvalue(),));} ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ),) { (__tmp_254, __tmp_258,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_254 ).bind_lvalue_const(), (__tmp_258 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_253));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_252,) => {
                (*__tmp_252).put(
                    (({
                        temporary!(__tmp_259 = (*v).begin());
                        temporary!(__tmp_260 = (*v).end());
                        count_55(
                            ParameterObject::bind(&mut __tmp_259),
                            ParameterObject::bind(&mut __tmp_260),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_265: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_266: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_264: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_270: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_271: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_269: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_273: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_262 = {
                ( ( match ((temporary!(__tmp_264, {let __it = (temporary!(__tmp_265 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_266 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); Constructor::construct((&raw mut __tmp_264), (__it.bind_lvalue_const(),)); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if LessThanComparable::is_less( Indirection::indirection((&raw mut __tmp_264).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { CopyAssignable::copy_assign((&raw mut __tmp_264).bind_lvalue(), __it.bind_lvalue_const()); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } }} ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ),) { (__tmp_263, __tmp_267,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_263 ).bind_lvalue_const(), (__tmp_267 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_262));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_261,) => {
                (( * __tmp_261 ) ).put((( ( match ((temporary!(__tmp_269, ( { temporary!(__tmp_270 = (( * v ) ).begin() ); temporary!(__tmp_271 = (( * v ) ).end() ); min_element_56 ( &raw mut __tmp_269 , ParameterObject::bind(& mut __tmp_270) , ParameterObject::bind(& mut __tmp_271) , ) } ) ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), (temporary!(__tmp_273 = (( * v ) ).begin() ) as *const RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ),) { (__tmp_268, __tmp_272,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_268 ).bind_lvalue_const(), (__tmp_272 ).bind_lvalue_const()); __r} } } ) as i64 ) ));
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_277 = {
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((0_usize ))) ;
                    let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((1_usize ))) ;
                    operator_cmp_26(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_277));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_276,) => {
            (( * __tmp_276 ) ).put((( ( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((0_usize ))) ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((2_usize ))) ; operator_eq_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
            &raw mut (*__tmp_276)
        }
    } as *mut Stream),)
    {
        (__tmp_275,) => {
            (( * __tmp_275 ) ).put((( libcc2rs::is_gteq((( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((1_usize ))) ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((2_usize ))) ; operator_cmp_26 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) )) ) ));
            &raw mut (*__tmp_275)
        }
    } as *mut Stream),)
    {
        (__tmp_274,) => {
            (( * __tmp_274 ) ).put((( ( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((0_usize ))) ; operator_eq_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
        }
    };
    {
        temporary!(__tmp_278: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_279: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_278 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_279 = (*v).end()))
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
        temporary!(__tmp_282: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_283: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_281: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_280: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_284: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_280, Constructor::construct((&raw mut __tmp_280), ((temporary!(__tmp_281, {let __it = (temporary!(__tmp_282 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_283 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_281), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_281), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_281).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_281).bind_lvalue()); <std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_281).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_281).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_284, Constructor::construct((&raw mut __tmp_284), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_287: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_288: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_286,) => {
                    (*__tmp_286).put(
                        ({
                            temporary!(__tmp_287 = (*v).begin());
                            temporary!(__tmp_288 = (*v).end());
                            binary_search_57(
                                ParameterObject::bind(&mut __tmp_287),
                                ParameterObject::bind(&mut __tmp_288),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_286)
                }
            } as *mut Stream),)
            {
                (__tmp_285,) => {
                    (( * __tmp_285 ) ).put((( ( { let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & (*(( * v ) ).element((1_usize ))) ; operator_eq_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_58(
    v : ParameterObject<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let v = (v.as_ptr() as *mut CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    object!(x, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(LvalueRef::bind(& (*(( * v ) ).element((1_usize ))) )));
    {
        temporary!(__tmp_293: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_294: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_292: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_296: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_297: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_290 = {
                ( ( match ((temporary!(__tmp_292, {let __it = (temporary!(__tmp_293 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_294 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ((&x )).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct((&raw mut __tmp_292), (__it.bind_rvalue(),));} ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ),) { (__tmp_291, __tmp_295,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_291 ).bind_lvalue_const(), (__tmp_295 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_290));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_289,) => {
                (*__tmp_289).put(
                    (({
                        temporary!(__tmp_296 = (*v).begin());
                        temporary!(__tmp_297 = (*v).end());
                        count_59(
                            ParameterObject::bind(&mut __tmp_296),
                            ParameterObject::bind(&mut __tmp_297),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_302: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_303: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_301: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_307: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_308: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_306: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_310: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_299 = {
                ( ( match ((temporary!(__tmp_301, {let __it = (temporary!(__tmp_302 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_303 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); Constructor::construct((&raw mut __tmp_301), (__it.bind_lvalue_const(),)); if NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if LessThanComparable::is_less( Indirection::indirection((&raw mut __tmp_301).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { CopyAssignable::copy_assign((&raw mut __tmp_301).bind_lvalue(), __it.bind_lvalue_const()); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } }} ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), (& mut ((( * v ) ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ),) { (__tmp_300, __tmp_304,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_300 ).bind_lvalue_const(), (__tmp_304 ).bind_lvalue_const()); __r} } } ) as i64 )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_299));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_298,) => {
                (( * __tmp_298 ) ).put((( ( match ((temporary!(__tmp_306, ( { temporary!(__tmp_307 = (( * v ) ).begin() ); temporary!(__tmp_308 = (( * v ) ).end() ); min_element_60 ( &raw mut __tmp_306 , ParameterObject::bind(& mut __tmp_307) , ParameterObject::bind(& mut __tmp_308) , ) } ) ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), (temporary!(__tmp_310 = (( * v ) ).begin() ) as *const RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ),) { (__tmp_305, __tmp_309,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_305 ).bind_lvalue_const(), (__tmp_309 ).bind_lvalue_const()); __r} } } ) as i64 ) ));
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_314 = {
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((0_usize ))) ;
                    let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((1_usize ))) ;
                    operator_cmp_9(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_314));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_313,) => {
            (( * __tmp_313 ) ).put((( ( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((0_usize ))) ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((2_usize ))) ; operator_eq_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
            &raw mut (*__tmp_313)
        }
    } as *mut Stream),)
    {
        (__tmp_312,) => {
            (( * __tmp_312 ) ).put((( libcc2rs::is_gteq((( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((1_usize ))) ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((2_usize ))) ; operator_cmp_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) )) ) ));
            &raw mut (*__tmp_312)
        }
    } as *mut Stream),)
    {
        (__tmp_311,) => {
            (( * __tmp_311 ) ).put((( ( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((0_usize ))) ; operator_eq_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
        }
    };
    {
        temporary!(__tmp_315: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_316: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_315 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_316 = (*v).end()))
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
        temporary!(__tmp_319: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_320: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_318: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_317: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_321: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_317, Constructor::construct((&raw mut __tmp_317), ((temporary!(__tmp_318, {let __it = (temporary!(__tmp_319 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_320 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_318), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_318), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_318).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_318).bind_lvalue()); <std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_318).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_318).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_321, Constructor::construct((&raw mut __tmp_321), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_324: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_325: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_323,) => {
                    (*__tmp_323).put(
                        ({
                            temporary!(__tmp_324 = (*v).begin());
                            temporary!(__tmp_325 = (*v).end());
                            binary_search_61(
                                ParameterObject::bind(&mut __tmp_324),
                                ParameterObject::bind(&mut __tmp_325),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_323)
                }
            } as *mut Stream),)
            {
                (__tmp_322,) => {
                    (( * __tmp_322 ) ).put((( ( { let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = {let __a: *const _ = (&mut *(( * v ) ).element((0_usize )) ); let __b: *const _ = (&mut *(( * v ) ).element((1_usize )) ); if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} ; let _b: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & (*(( * v ) ).element((1_usize ))) ; operator_eq_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn run_62(v: ParameterObject<CxxVector<std_list_int__std_allocator_int__>>) {
    let v = (v.as_ptr() as *mut CxxVector<std_list_int__std_allocator_int__>);
    object!(
        x,
        std_list_int__std_allocator_int__::constructor_6(LvalueRef::bind(
            &(*(*v).element((1_usize)))
        ))
    );
    {
        temporary!(__tmp_330: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_331: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_329: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_333: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_334: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_327 = {
                ((match (
                    (temporary!(__tmp_329, {
                        let __it = (temporary!(__tmp_330 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_331 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_329), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                ) {
                    (__tmp_328, __tmp_332) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_328).bind_lvalue_const(),
                            (__tmp_332).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_327));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_326,) => {
                (*__tmp_326).put(
                    (({
                        temporary!(__tmp_333 = (*v).begin());
                        temporary!(__tmp_334 = (*v).end());
                        count_63(
                            ParameterObject::bind(&mut __tmp_333),
                            ParameterObject::bind(&mut __tmp_334),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_339: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_340: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_338: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_344: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_345: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_343: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_347: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_336 = {
                ((match (
                    (temporary!(__tmp_338, {
                        let __it = (temporary!(__tmp_339 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_340 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_338), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_338).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_338).bind_lvalue(),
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
                    (__tmp_337, __tmp_341) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_337).bind_lvalue_const(),
                            (__tmp_341).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_336));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_335,) => {
                (*__tmp_335).put(
                    ((match (
                        (temporary!(
                            __tmp_343,
                            ({
                                temporary!(__tmp_344 = (*v).begin());
                                temporary!(__tmp_345 = (*v).end());
                                min_element_64(
                                    &raw mut __tmp_343,
                                    ParameterObject::bind(&mut __tmp_344),
                                    ParameterObject::bind(&mut __tmp_345),
                                )
                            })
                        )
                            as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                        (temporary!(__tmp_347 = (*v).begin())
                            as *const RandomAccessIterator<std_list_int__std_allocator_int__>),
                    ) {
                        (__tmp_342, __tmp_346) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_342).bind_lvalue_const(),
                                (__tmp_346).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_351 = {
            (libcc2rs::is_lt(
                ({
                    let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element((0_usize)));
                    let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element((1_usize)));
                    operator_cmp_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            ))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_351));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_350,) => {
            (*__tmp_350).put(
                ({
                    let _a: *const std_list_int__std_allocator_int__ = &(*(*v).element((0_usize)));
                    let _b: *const std_list_int__std_allocator_int__ = &(*(*v).element((2_usize)));
                    operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            );
            &raw mut (*__tmp_350)
        }
    } as *mut Stream),)
    {
        (__tmp_349,) => {
            (*__tmp_349).put(
                (libcc2rs::is_gteq(
                    ({
                        let _a: *const std_list_int__std_allocator_int__ =
                            &(*(*v).element((1_usize)));
                        let _b: *const std_list_int__std_allocator_int__ =
                            &(*(*v).element((2_usize)));
                        operator_cmp_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }),
                )),
            );
            &raw mut (*__tmp_349)
        }
    } as *mut Stream),)
    {
        (__tmp_348,) => {
            (*__tmp_348).put(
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
                    operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }),
            );
        }
    };
    {
        temporary!(__tmp_352: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_353: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_352 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_353 = (*v).end()))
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
        temporary!(__tmp_356: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_357: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_355: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_354: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_358: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_354, Constructor::construct((&raw mut __tmp_354), ((temporary!(__tmp_355, {let __it = (temporary!(__tmp_356 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_357 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_355), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_355), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_355).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_355).bind_lvalue()); <std_list_int__std_allocator_int__  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_355).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_355).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_358, Constructor::construct((&raw mut __tmp_358), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_361: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_362: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_360,) => {
                    (*__tmp_360).put(
                        ({
                            temporary!(__tmp_361 = (*v).begin());
                            temporary!(__tmp_362 = (*v).end());
                            binary_search_65(
                                ParameterObject::bind(&mut __tmp_361),
                                ParameterObject::bind(&mut __tmp_362),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_360)
                }
            } as *mut Stream),)
            {
                (__tmp_359,) => {
                    (*__tmp_359).put(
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
                            operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
pub unsafe fn run_66(
    v: ParameterObject<CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let v = (v.as_ptr() as *mut CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    object!(
        x,
        (CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>),
        |x| Constructor::construct((x), ((&mut *(*v).element((1_usize))).bind_lvalue_const(),))
    );
    {
        temporary!(__tmp_367: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_368: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_366: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_370: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_371: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_364 = {
                ((match (
                    (temporary!(__tmp_366, {
                        let __it = (temporary!(__tmp_367 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_368 = (*v).end()))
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
                        Constructor::construct((&raw mut __tmp_366), (__it.bind_rvalue(),));
                    })
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >),
                    (&mut ((*v).begin())
                        as *const RandomAccessIterator<
                            CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                        >),
                ) {
                    (__tmp_365, __tmp_369) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_365).bind_lvalue_const(),
                            (__tmp_369).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_364));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_363,) => {
                (*__tmp_363).put(
                    (({
                        temporary!(__tmp_370 = (*v).begin());
                        temporary!(__tmp_371 = (*v).end());
                        count_67(
                            ParameterObject::bind(&mut __tmp_370),
                            ParameterObject::bind(&mut __tmp_371),
                            LvalueRef::bind(&x),
                        )
                    }) as i64),
                );
            }
        }
    };
    {
        temporary!(__tmp_376: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_377: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_375: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_381: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_382: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_380: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_384: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        match (({
            let mut __tmp_373 = {
                ((match (
                    (temporary!(__tmp_375, {
                        let __it = (temporary!(__tmp_376 = (*v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_377 = (*v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_375), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_375).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_375).bind_lvalue(),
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
                    (__tmp_374, __tmp_378) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (__tmp_374).bind_lvalue_const(),
                            (__tmp_378).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_373));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_372,) => {
                (*__tmp_372).put(
                    ((match (
                        (temporary!(
                            __tmp_380,
                            ({
                                temporary!(__tmp_381 = (*v).begin());
                                temporary!(__tmp_382 = (*v).end());
                                min_element_68(
                                    &raw mut __tmp_380,
                                    ParameterObject::bind(&mut __tmp_381),
                                    ParameterObject::bind(&mut __tmp_382),
                                )
                            })
                        )
                            as *const RandomAccessIterator<
                                CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                            >),
                        (temporary!(__tmp_384 = (*v).begin())
                            as *const RandomAccessIterator<
                                CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>,
                            >),
                    ) {
                        (__tmp_379, __tmp_383) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_379).bind_lvalue_const(),
                                (__tmp_383).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64),
                );
            }
        }
    };
    match ((match ((match (({
        let mut __tmp_388 = {
            (is_lt(CxxVector::compare_three_way(
                (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                (&mut *(*v).element((1_usize))).bind_lvalue_const(),
            )))
        };
        {
            (*libcc2rs::cout_unsafe()).put((__tmp_388));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_387,) => {
            (*__tmp_387).put(
                (Cpp17EqualityComparable::is_equal(
                    (&mut *(*v).element((0_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                )),
            );
            &raw mut (*__tmp_387)
        }
    } as *mut Stream),)
    {
        (__tmp_386,) => {
            (*__tmp_386).put(
                (is_gteq(CxxVector::compare_three_way(
                    (&mut *(*v).element((1_usize))).bind_lvalue_const(),
                    (&mut *(*v).element((2_usize))).bind_lvalue_const(),
                ))),
            );
            &raw mut (*__tmp_386)
        }
    } as *mut Stream),)
    {
        (__tmp_385,) => {
            (*__tmp_385).put(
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
        temporary!(__tmp_389: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_390: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_389 = (*v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_390 = (*v).end()))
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
        temporary!(__tmp_393: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_394: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_392: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_391: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_395: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        CxxVector::erase_range((v ).bind_lvalue(), (temporary!(__tmp_391, Constructor::construct((&raw mut __tmp_391), ((temporary!(__tmp_392, {let __it = (temporary!(__tmp_393 = (( * v ) ).begin() )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_394 = (( * v ) ).end() )).bind_parameter_object().as_ptr(); if Cpp17EqualityComparable::is_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { Constructor::construct((&raw mut __tmp_392), (__last.bind_rvalue(),)); } else { Constructor::construct((&raw mut __tmp_392), (__it.bind_lvalue_const(),)); PrefixIncrement::prefix_increment(__it.bind_lvalue()); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection((&raw mut __tmp_392).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const()), ) { PrefixIncrement::prefix_increment((&raw mut __tmp_392).bind_lvalue()); <CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>  as AssignableFrom<_>>::assign_from(Indirection::indirection((&raw mut __tmp_392).bind_lvalue_const()), Indirection::indirection(__it.bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.bind_lvalue()); } PrefixIncrement::prefix_increment((&raw mut __tmp_392).bind_lvalue()); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_395, Constructor::construct((&raw mut __tmp_395), ((& mut ((( * v ) ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_398: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_399: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put((((*v).size()) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_397,) => {
                    (*__tmp_397).put(
                        ({
                            temporary!(__tmp_398 = (*v).begin());
                            temporary!(__tmp_399 = (*v).end());
                            binary_search_69(
                                ParameterObject::bind(&mut __tmp_398),
                                ParameterObject::bind(&mut __tmp_399),
                                LvalueRef::bind(&x),
                            )
                        }),
                    );
                    &raw mut (*__tmp_397)
                }
            } as *mut Stream),)
            {
                (__tmp_396,) => {
                    (*__tmp_396).put(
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
        temporary!(__tmp_401: [ CxxVector<i32> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_400: CxxVector<CxxVector<i32>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_400,
                Constructor::construct(
                    (&raw mut __tmp_400),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_401, {
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_401)[0]),
                                ((&mut (CxxInitializerList::new(
                                    (&mut ([3, 1]) as *const i32),
                                    2,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_401)[1]),
                                (
                                    (&mut (CxxInitializerList::new((&mut ([2]) as *const i32), 1)))
                                        .bind_parameter_object(),
                                ),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_401)[2]),
                                ((&mut (CxxInitializerList::new(
                                    (&mut ([3, 1]) as *const i32),
                                    2,
                                )))
                                    .bind_parameter_object(),),
                            );
                            Constructor::construct((&raw mut (*&raw mut __tmp_401)[3]), ());
                        }) as *const CxxVector<i32>),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_30(ParameterObject::bind(&mut __tmp_400))
        })
    };
    {
        temporary!(__tmp_404: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_405: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_406: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_407: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_403: [ CxxVector<Vec<libc::c_char>> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_402: CxxVector<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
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
                                    (temporary!(
                                        __tmp_404 = [std::slice::from_raw_parts(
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
                                (&raw mut (*&raw mut __tmp_403)[1]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_405 = [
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
                                (&raw mut (*&raw mut __tmp_403)[2]),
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
                                (&raw mut (*&raw mut __tmp_403)[3]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_407 = [std::slice::from_raw_parts(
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
            run_34(ParameterObject::bind(&mut __tmp_402))
        })
    };
    {
        temporary!(__tmp_409: [ (Vec<libc::c_char>, i32) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_408: CxxVector<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_408,
                Constructor::construct(
                    (&raw mut __tmp_408),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_409 = [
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
            run_38(ParameterObject::bind(&mut __tmp_408))
        })
    };
    {
        temporary!(__tmp_411: [ (i32, Vec<libc::c_char>) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_410: CxxVector<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_410,
                Constructor::construct(
                    (&raw mut __tmp_410),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_411 = [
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
            run_42(ParameterObject::bind(&mut __tmp_410))
        })
    };
    {
        temporary!(__tmp_413: [ [Vec<libc::c_char>; 2] ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_412: CxxVector<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_412,
                Constructor::construct(
                    (&raw mut __tmp_412),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_413 = [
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
            run_46(ParameterObject::bind(&mut __tmp_412))
        })
    };
    {
        temporary!(__tmp_414: CxxVector<[i32; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_414,
                Constructor::construct(
                    (&raw mut __tmp_414),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([([2, 1,]), ([1, 2,]), ([2, 1,]), ([0, 5,]),]) as *const [i32; 2]),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_50(ParameterObject::bind(&mut __tmp_414))
        })
    };
    {
        temporary!(__tmp_417: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_418: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_419: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_420: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_416: [ std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_415: CxxVector<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_415, Constructor::construct((&raw mut __tmp_415), ((& mut (CxxInitializerList::new(((temporary!(__tmp_416, { std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_416)[0], & std::mem::transmute(*b"b\0") , RvalueRef::bind(temporary!(__tmp_417 = 1 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_416)[1], & std::mem::transmute(*b"a\0") , RvalueRef::bind(temporary!(__tmp_418 = 9 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_416)[2], & std::mem::transmute(*b"b\0") , RvalueRef::bind(temporary!(__tmp_419 = 1 ) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(&raw mut (*&raw mut __tmp_416)[3], & std::mem::transmute(*b"a\0") , RvalueRef::bind(temporary!(__tmp_420 = 2 ) )) ;
} )  as *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ )), 4) )).bind_parameter_object(),)) );
            run_54(ParameterObject::bind(&mut __tmp_415))
        })
    };
    {
        temporary!(__tmp_424: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_423: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_426: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_425: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_428: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_427: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_430: [ Vec<libc::c_char> ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_429: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_422: [ std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_421: CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_421, Constructor::construct((&raw mut __tmp_421), ((& mut (CxxInitializerList::new(((temporary!(__tmp_422, { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(&raw mut (*&raw mut __tmp_422)[0], ParameterObject::bind(temporary!(__tmp_423 = CxxInitializerList::new(((temporary!(__tmp_424 = [ std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(&raw mut (*&raw mut __tmp_422)[1], ParameterObject::bind(temporary!(__tmp_425 = CxxInitializerList::new(((temporary!(__tmp_426 = [ std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 2) )) ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(&raw mut (*&raw mut __tmp_422)[2], ParameterObject::bind(temporary!(__tmp_427 = CxxInitializerList::new(((temporary!(__tmp_428 = [ std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(&raw mut (*&raw mut __tmp_422)[3], ParameterObject::bind(temporary!(__tmp_429 = CxxInitializerList::new(((temporary!(__tmp_430 = [ std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char> )), 1) )) ) ;
} )  as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ )), 4) )).bind_parameter_object(),)) );
            run_58(ParameterObject::bind(&mut __tmp_421))
        })
    };
    {
        temporary!(__tmp_434: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_433: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_436: [ i32 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_435: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_438: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_437: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_432: [ std_list_int__std_allocator_int__ ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_431: CxxVector<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_431,
                Constructor::construct(
                    (&raw mut __tmp_431),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_432, {
                            std_list_int__std_allocator_int__::constructor_5(
                                &raw mut (*&raw mut __tmp_432)[0],
                                ParameterObject::bind(temporary!(
                                    __tmp_433 = CxxInitializerList::new(
                                        (temporary!(__tmp_434 = [3, 1,]) as *const i32),
                                        2
                                    )
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_5(
                                &raw mut (*&raw mut __tmp_432)[1],
                                ParameterObject::bind(temporary!(
                                    __tmp_435 = CxxInitializerList::new(
                                        (temporary!(__tmp_436 = [2,]) as *const i32),
                                        1
                                    )
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_5(
                                &raw mut (*&raw mut __tmp_432)[2],
                                ParameterObject::bind(temporary!(
                                    __tmp_437 = CxxInitializerList::new(
                                        (temporary!(__tmp_438 = [3, 1,]) as *const i32),
                                        2
                                    )
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_1(
                                &raw mut (*&raw mut __tmp_432)[3],
                            );
                        }) as *const std_list_int__std_allocator_int__),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_62(ParameterObject::bind(&mut __tmp_431))
        })
    };
    {
        temporary!(__tmp_441: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_442: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_443: [ (Vec<libc::c_char>, Vec<libc::c_char>) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_440: [ CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)> ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_439: CxxVector<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_439,
                Constructor::construct(
                    (&raw mut __tmp_439),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(__tmp_440, {
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_440)[0]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_441 = [(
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
                                (&raw mut (*&raw mut __tmp_440)[1]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_442 = [(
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
                                (&raw mut (*&raw mut __tmp_440)[2]),
                                ((&mut (CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_443 = [(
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
                            Constructor::construct((&raw mut (*&raw mut __tmp_440)[3]), ());
                        })
                            as *const CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>),
                        4
                    )))
                        .bind_parameter_object(),)
                )
            );
            run_66(ParameterObject::bind(&mut __tmp_439))
        })
    };
    0
}
pub unsafe fn advance_by_70(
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
pub unsafe fn advance_by_71(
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
pub unsafe fn advance_by_72(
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
pub unsafe fn advance_by_73(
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
pub unsafe fn advance_by_74(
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
pub unsafe fn advance_by_75(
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
pub unsafe fn advance_by_76(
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
pub unsafe fn advance_by_77(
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
pub unsafe fn advance_by_78(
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
pub unsafe fn advance_by_79(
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
pub unsafe fn advance_80(it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    advance_by_70(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_81(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    advance_by_71(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_82(
    it: LvalueRef<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    advance_by_72(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_83(
    it: LvalueRef<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    advance_by_73(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_84(it: LvalueRef<RandomAccessIterator<[Vec<libc::c_char>; 2]>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    advance_by_74(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_85(it: LvalueRef<RandomAccessIterator<[i32; 2]>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    advance_by_75(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_86(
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
    advance_by_76(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_87(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    advance_by_77(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_88(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    advance_by_78(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_89(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut n: i64,
) {
    let it = (it.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    advance_by_79(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_90(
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
pub unsafe fn distance_between_91(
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
pub unsafe fn distance_between_92(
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
pub unsafe fn distance_between_93(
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
pub unsafe fn distance_between_94(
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
pub unsafe fn distance_between_95(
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
pub unsafe fn distance_between_96(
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
pub unsafe fn distance_between_97(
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
pub unsafe fn distance_between_98(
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
pub unsafe fn distance_between_99(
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
pub unsafe fn distance_100(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    {
        temporary!(__tmp_444: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_445: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_444,
                Constructor::construct((&raw mut __tmp_444), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_445,
                Constructor::construct((&raw mut __tmp_445), ((last).bind_lvalue_const(),))
            );
            distance_between_90(
                ParameterObject::bind(&mut __tmp_444),
                ParameterObject::bind(&mut __tmp_445),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_101(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    {
        temporary!(__tmp_446: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_447: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_446,
                Constructor::construct((&raw mut __tmp_446), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_447,
                Constructor::construct((&raw mut __tmp_447), ((last).bind_lvalue_const(),))
            );
            distance_between_91(
                ParameterObject::bind(&mut __tmp_446),
                ParameterObject::bind(&mut __tmp_447),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_102(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    {
        temporary!(__tmp_448: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_449: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_448,
                Constructor::construct((&raw mut __tmp_448), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_449,
                Constructor::construct((&raw mut __tmp_449), ((last).bind_lvalue_const(),))
            );
            distance_between_92(
                ParameterObject::bind(&mut __tmp_448),
                ParameterObject::bind(&mut __tmp_449),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_103(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    {
        temporary!(__tmp_450: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_451: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_450,
                Constructor::construct((&raw mut __tmp_450), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_451,
                Constructor::construct((&raw mut __tmp_451), ((last).bind_lvalue_const(),))
            );
            distance_between_93(
                ParameterObject::bind(&mut __tmp_450),
                ParameterObject::bind(&mut __tmp_451),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_104(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    {
        temporary!(__tmp_452: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_453: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_452,
                Constructor::construct((&raw mut __tmp_452), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_453,
                Constructor::construct((&raw mut __tmp_453), ((last).bind_lvalue_const(),))
            );
            distance_between_94(
                ParameterObject::bind(&mut __tmp_452),
                ParameterObject::bind(&mut __tmp_453),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_105(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    {
        temporary!(__tmp_454: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_455: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_454,
                Constructor::construct((&raw mut __tmp_454), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_455,
                Constructor::construct((&raw mut __tmp_455), ((last).bind_lvalue_const(),))
            );
            distance_between_95(
                ParameterObject::bind(&mut __tmp_454),
                ParameterObject::bind(&mut __tmp_455),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_106(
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
        temporary!(__tmp_456: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_457: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_456,
                Constructor::construct((&raw mut __tmp_456), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_457,
                Constructor::construct((&raw mut __tmp_457), ((last).bind_lvalue_const(),))
            );
            distance_between_96(
                ParameterObject::bind(&mut __tmp_456),
                ParameterObject::bind(&mut __tmp_457),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_107(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    {
        temporary!(__tmp_458: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_459: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_458,
                Constructor::construct((&raw mut __tmp_458), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_459,
                Constructor::construct((&raw mut __tmp_459), ((last).bind_lvalue_const(),))
            );
            distance_between_97(
                ParameterObject::bind(&mut __tmp_458),
                ParameterObject::bind(&mut __tmp_459),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_108(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    {
        temporary!(__tmp_460: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_461: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_460,
                Constructor::construct((&raw mut __tmp_460), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_461,
                Constructor::construct((&raw mut __tmp_461), ((last).bind_lvalue_const(),))
            );
            distance_between_98(
                ParameterObject::bind(&mut __tmp_460),
                ParameterObject::bind(&mut __tmp_461),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn distance_109(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> isize {
    let first = (first.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    let last = (last.as_ptr()
        as *mut RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>>);
    {
        temporary!(__tmp_462: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_463: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_462,
                Constructor::construct((&raw mut __tmp_462), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_463,
                Constructor::construct((&raw mut __tmp_463), ((last).bind_lvalue_const(),))
            );
            distance_between_99(
                ParameterObject::bind(&mut __tmp_462),
                ParameterObject::bind(&mut __tmp_463),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn count_31(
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
pub unsafe fn count_35(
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
pub unsafe fn count_39(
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
pub unsafe fn count_43(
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
pub unsafe fn count_47(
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
pub unsafe fn count_51(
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
pub unsafe fn count_55(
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
                operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_59(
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
                operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_63(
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
                operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn count_67(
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
pub unsafe fn lower_bound_110(
    __return: *mut RandomAccessIterator<CxxVector<i32>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let value = (value.as_ptr() as *const CxxVector<i32>);
    let mut n: isize = {
        temporary!(__tmp_464: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_465: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_464,
                Constructor::construct((&raw mut __tmp_464), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_465,
                Constructor::construct((&raw mut __tmp_465), ((last).bind_lvalue_const(),))
            );
            distance_100(
                ParameterObject::bind(&mut __tmp_464),
                ParameterObject::bind(&mut __tmp_465),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<CxxVector<i32>>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_80(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn lower_bound_111(
    __return: *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<libc::c_char>>>>,
    value: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<Vec<libc::c_char>>>);
    let value = (value.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let mut n: isize = {
        temporary!(__tmp_466: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        temporary!(__tmp_467: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_466,
                Constructor::construct((&raw mut __tmp_466), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_467,
                Constructor::construct((&raw mut __tmp_467), ((last).bind_lvalue_const(),))
            );
            distance_101(
                ParameterObject::bind(&mut __tmp_466),
                ParameterObject::bind(&mut __tmp_467),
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
        advance_81(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn lower_bound_112(
    __return: *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>,
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
    let mut n: isize = {
        temporary!(__tmp_468: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_469: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_468,
                Constructor::construct((&raw mut __tmp_468), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_469,
                Constructor::construct((&raw mut __tmp_469), ((last).bind_lvalue_const(),))
            );
            distance_102(
                ParameterObject::bind(&mut __tmp_468),
                ParameterObject::bind(&mut __tmp_469),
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
        advance_82(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn lower_bound_113(
    __return: *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>,
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
    let mut n: isize = {
        temporary!(__tmp_470: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_471: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_470,
                Constructor::construct((&raw mut __tmp_470), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_471,
                Constructor::construct((&raw mut __tmp_471), ((last).bind_lvalue_const(),))
            );
            distance_103(
                ParameterObject::bind(&mut __tmp_470),
                ParameterObject::bind(&mut __tmp_471),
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
        advance_83(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn lower_bound_114(
    __return: *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>,
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let value = (value.as_ptr() as *const [Vec<libc::c_char>; 2]);
    let mut n: isize = {
        temporary!(__tmp_472: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_473: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_472,
                Constructor::construct((&raw mut __tmp_472), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_473,
                Constructor::construct((&raw mut __tmp_473), ((last).bind_lvalue_const(),))
            );
            distance_104(
                ParameterObject::bind(&mut __tmp_472),
                ParameterObject::bind(&mut __tmp_473),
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
        advance_84(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn lower_bound_115(
    __return: *mut RandomAccessIterator<[i32; 2]>,
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let value = (value.as_ptr() as *const [i32; 2]);
    let mut n: isize = {
        temporary!(__tmp_474: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_475: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_474,
                Constructor::construct((&raw mut __tmp_474), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_475,
                Constructor::construct((&raw mut __tmp_475), ((last).bind_lvalue_const(),))
            );
            distance_105(
                ParameterObject::bind(&mut __tmp_474),
                ParameterObject::bind(&mut __tmp_475),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<[i32; 2]>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_85(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn lower_bound_116(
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
        temporary!(__tmp_476: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        temporary!(__tmp_477: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_476,
                Constructor::construct((&raw mut __tmp_476), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_477,
                Constructor::construct((&raw mut __tmp_477), ((last).bind_lvalue_const(),))
            );
            distance_106(
                ParameterObject::bind(&mut __tmp_476),
                ParameterObject::bind(&mut __tmp_477),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), |middle| Constructor::construct((middle), ((first ).bind_lvalue_const(),)) );
        advance_86(LvalueRef::bind(&mut middle), (half as i64));
        if libcc2rs::is_lt(
            ({
                let _a: *const std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  = & ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ;
                operator_cmp_26(LvalueRef::bind(_a), LvalueRef::bind(value))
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
pub unsafe fn lower_bound_117(
    __return: *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let value = (value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let mut n: isize = {
        temporary!(__tmp_478: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        temporary!(__tmp_479: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_478,
                Constructor::construct((&raw mut __tmp_478), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_479,
                Constructor::construct((&raw mut __tmp_479), ((last).bind_lvalue_const(),))
            );
            distance_107(
                ParameterObject::bind(&mut __tmp_478),
                ParameterObject::bind(&mut __tmp_479),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |middle| Constructor::construct((middle), ((first ).bind_lvalue_const(),)) );
        advance_87(LvalueRef::bind(&mut middle), (half as i64));
        if libcc2rs::is_lt(
            ({
                let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ;
                operator_cmp_9(LvalueRef::bind(_a), LvalueRef::bind(value))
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
pub unsafe fn lower_bound_118(
    __return: *mut RandomAccessIterator<std_list_int__std_allocator_int__>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_list_int__std_allocator_int__>);
    let value = (value.as_ptr() as *const std_list_int__std_allocator_int__);
    let mut n: isize = {
        temporary!(__tmp_480: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_481: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_480,
                Constructor::construct((&raw mut __tmp_480), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_481,
                Constructor::construct((&raw mut __tmp_481), ((last).bind_lvalue_const(),))
            );
            distance_108(
                ParameterObject::bind(&mut __tmp_480),
                ParameterObject::bind(&mut __tmp_481),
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
        advance_88(LvalueRef::bind(&mut middle), (half as i64));
        if libcc2rs::is_lt(
            ({
                let _a: *const std_list_int__std_allocator_int__ =
                    &(*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__));
                operator_cmp_29(LvalueRef::bind(_a), LvalueRef::bind(value))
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
pub unsafe fn lower_bound_119(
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
        temporary!(__tmp_482: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        temporary!(__tmp_483: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_482,
                Constructor::construct((&raw mut __tmp_482), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_483,
                Constructor::construct((&raw mut __tmp_483), ((last).bind_lvalue_const(),))
            );
            distance_109(
                ParameterObject::bind(&mut __tmp_482),
                ParameterObject::bind(&mut __tmp_483),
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
        advance_89(LvalueRef::bind(&mut middle), (half as i64));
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
pub unsafe fn binary_search_33(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>);
    let value = (value.as_ptr() as *const CxxVector<i32>);
    object!(it, (RandomAccessIterator<CxxVector<i32>>), |it| {
        temporary!(__tmp_484: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_485: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_484,
                Constructor::construct((&raw mut __tmp_484), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_485,
                Constructor::construct((&raw mut __tmp_485), ((last).bind_lvalue_const(),))
            );
            lower_bound_110(
                it,
                ParameterObject::bind(&mut __tmp_484),
                ParameterObject::bind(&mut __tmp_485),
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
pub unsafe fn binary_search_37(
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
            temporary!(__tmp_486: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
            temporary!(__tmp_487: RandomAccessIterator<CxxVector<Vec<libc::c_char>>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_486,
                    Constructor::construct((&raw mut __tmp_486), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_487,
                    Constructor::construct((&raw mut __tmp_487), ((last).bind_lvalue_const(),))
                );
                lower_bound_111(
                    it,
                    ParameterObject::bind(&mut __tmp_486),
                    ParameterObject::bind(&mut __tmp_487),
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
pub unsafe fn binary_search_41(
    first: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    last: ParameterObject<RandomAccessIterator<(Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(Vec<libc::c_char>, i32)>);
    let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
    object!(it, (RandomAccessIterator<(Vec<libc::c_char>, i32)>), |it| {
        temporary!(__tmp_488: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_489: RandomAccessIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_488,
                Constructor::construct((&raw mut __tmp_488), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_489,
                Constructor::construct((&raw mut __tmp_489), ((last).bind_lvalue_const(),))
            );
            lower_bound_112(
                it,
                ParameterObject::bind(&mut __tmp_488),
                ParameterObject::bind(&mut __tmp_489),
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
pub unsafe fn binary_search_45(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>);
    let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
    object!(it, (RandomAccessIterator<(i32, Vec<libc::c_char>)>), |it| {
        temporary!(__tmp_490: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_491: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_490,
                Constructor::construct((&raw mut __tmp_490), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_491,
                Constructor::construct((&raw mut __tmp_491), ((last).bind_lvalue_const(),))
            );
            lower_bound_113(
                it,
                ParameterObject::bind(&mut __tmp_490),
                ParameterObject::bind(&mut __tmp_491),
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
pub unsafe fn binary_search_49(
    first: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    last: ParameterObject<RandomAccessIterator<[Vec<libc::c_char>; 2]>>,
    value: LvalueRef<Const<[Vec<libc::c_char>; 2]>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[Vec<libc::c_char>; 2]>);
    let value = (value.as_ptr() as *const [Vec<libc::c_char>; 2]);
    object!(it, (RandomAccessIterator<[Vec<libc::c_char>; 2]>), |it| {
        temporary!(__tmp_492: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_493: RandomAccessIterator<[Vec<libc::c_char>; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_492,
                Constructor::construct((&raw mut __tmp_492), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_493,
                Constructor::construct((&raw mut __tmp_493), ((last).bind_lvalue_const(),))
            );
            lower_bound_114(
                it,
                ParameterObject::bind(&mut __tmp_492),
                ParameterObject::bind(&mut __tmp_493),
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
pub unsafe fn binary_search_53(
    first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    value: LvalueRef<Const<[i32; 2]>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
    let value = (value.as_ptr() as *const [i32; 2]);
    object!(it, (RandomAccessIterator<[i32; 2]>), |it| {
        temporary!(__tmp_494: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_495: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_494,
                Constructor::construct((&raw mut __tmp_494), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_495,
                Constructor::construct((&raw mut __tmp_495), ((last).bind_lvalue_const(),))
            );
            lower_bound_115(
                it,
                ParameterObject::bind(&mut __tmp_494),
                ParameterObject::bind(&mut __tmp_495),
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
pub unsafe fn binary_search_57(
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
            temporary!(__tmp_496: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
            temporary!(__tmp_497: RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_496,
                    Constructor::construct((&raw mut __tmp_496), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_497,
                    Constructor::construct((&raw mut __tmp_497), ((last).bind_lvalue_const(),))
                );
                lower_bound_116(
                    it,
                    ParameterObject::bind(&mut __tmp_496),
                    ParameterObject::bind(&mut __tmp_497),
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
            operator_cmp_26 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) ) ) , )
        }),
    )));
}
pub unsafe fn binary_search_61(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let last = (last.as_ptr() as *mut RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> );
    let value = (value.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    object!(it, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |it| { temporary!(__tmp_498: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());temporary!(__tmp_499: RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> = ZeroInitialization::zero_init());( { temporary!(__tmp_498, Constructor::construct((&raw mut __tmp_498), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_499, Constructor::construct((&raw mut __tmp_499), ((last ).bind_lvalue_const(),)) ); lower_bound_117 ( it , ParameterObject::bind(& mut __tmp_498) , ParameterObject::bind(& mut __tmp_499) , LvalueRef ::bind ( value ) , ) } )  });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            let _a: *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = value ;
            operator_cmp_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) ) , )
        }),
    )));
}
pub unsafe fn binary_search_65(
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
            temporary!(__tmp_500: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
            temporary!(__tmp_501: RandomAccessIterator<std_list_int__std_allocator_int__> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_500,
                    Constructor::construct((&raw mut __tmp_500), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_501,
                    Constructor::construct((&raw mut __tmp_501), ((last).bind_lvalue_const(),))
                );
                lower_bound_118(
                    it,
                    ParameterObject::bind(&mut __tmp_500),
                    ParameterObject::bind(&mut __tmp_501),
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
            operator_cmp_29(
                LvalueRef::bind(_a),
                LvalueRef::bind(
                    &(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut std_list_int__std_allocator_int__)),
                ),
            )
        }),
    )));
}
pub unsafe fn binary_search_69(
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
            temporary!(__tmp_502: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
            temporary!(__tmp_503: RandomAccessIterator<CxxVector<(Vec<libc::c_char>, Vec<libc::c_char>)>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_502,
                    Constructor::construct((&raw mut __tmp_502), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_503,
                    Constructor::construct((&raw mut __tmp_503), ((last).bind_lvalue_const(),))
                );
                lower_bound_119(
                    it,
                    ParameterObject::bind(&mut __tmp_502),
                    ParameterObject::bind(&mut __tmp_503),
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
pub unsafe fn min_element_32(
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
pub unsafe fn min_element_36(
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
pub unsafe fn min_element_40(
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
pub unsafe fn min_element_44(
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
pub unsafe fn min_element_48(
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
pub unsafe fn min_element_52(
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
pub unsafe fn min_element_56(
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
                    operator_cmp_26(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
pub unsafe fn min_element_60(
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
                    operator_cmp_9(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
pub unsafe fn min_element_64(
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
                    operator_cmp_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
pub unsafe fn min_element_68(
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
                operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(b))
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
                operator_cmp_26(LvalueRef::bind(_a), LvalueRef::bind(b))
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
                operator_cmp_26(LvalueRef::bind(_a), LvalueRef::bind(b))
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
                operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(b))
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
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *mut Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); let b = (b.as_ptr() as *mut Self ); __return .write ( libcc2rs::is_lt((( { let _a: *const Self  = a ; operator_cmp_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) )) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( libcc2rs::is_lt((( { let _a: *const Self  = a ; operator_cmp_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) )) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); let b = (b.as_ptr() as *mut Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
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
                operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(b))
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
                operator_cmp_29(LvalueRef::bind(_a), LvalueRef::bind(b))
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
                operator_cmp_29(LvalueRef::bind(_a), LvalueRef::bind(b))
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
                operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(b))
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__return, LvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_list_int__std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_list_int__std_allocator_int__::constructor_6(__return, LvalueRef::bind(args));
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
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_list_int__std_allocator_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_list_int__std_allocator_int__::constructor_7(__return, RvalueRef::bind(args));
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
    std::cell::LazyCell::force(&*&raw const value_10);
}
