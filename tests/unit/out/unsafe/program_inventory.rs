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
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).container_).write(container);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        CxxVector::push_back(((*this).container_).bind_lvalue(), *value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_ptr() as *mut CxxVector<i32>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        base: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let base = base.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<libc::c_char> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        object!(position, RandomAccessIterator<libc::c_char>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > {
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_char__false__ {
    base_: std___cpp2rust_deque_iterator_char__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_char__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_char__false__ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_char__true__ {
    base_: std___cpp2rust_deque_iterator_char__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_char__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_char__true__ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<i32>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        object!(position, RandomAccessIterator<i32>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut i32)),
        );
    }    pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_3(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
    args: LvalueRef<Const<(libc::c_char, libc::c_char)>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    let args = args.as_ptr() as *const (libc::c_char, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_char__char__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_char__char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    args: LvalueRef<Const<libc::c_char>>,
) -> *mut libc::c_char {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *const libc::c_char;
    {
        return Box::leak(Box::new(*args)) as *mut libc::c_char;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_2_1(
                __p,
                *args_1,
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args_1: RvalueRef<u64>,
    args_2: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args_1 = args_1.as_ptr() as *mut u64;
    let args_2 = args_2.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_1(
                __p,
                RvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
    args: LvalueRef<(libc::c_char, libc::c_char)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    let args = args.as_ptr() as *mut (libc::c_char, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_char__char__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_char__char__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
    args: RvalueRef<(libc::c_char, libc::c_char)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    let args = args.as_ptr() as *mut (libc::c_char, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_char__char__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_char__char__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args: RvalueRef<(i32, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    args: RvalueRef<libc::c_char>,
) -> *mut libc::c_char {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        return Box::leak(Box::new(*args)) as *mut libc::c_char;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    args: LvalueRef<Const<libc::c_char>>,
) -> *mut libc::c_char {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *const libc::c_char;
    {
        return __cpp2rust_new_node_5(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_20(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_9(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_21(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return __cpp2rust_new_node_10(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_22(
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    args: RvalueRef<libc::c_char>,
) -> *mut libc::c_char {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        return __cpp2rust_new_node_18(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    mut object: *mut libc::c_char,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_char__char__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_25(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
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
pub unsafe fn __cpp2rust_delete_26(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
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
pub unsafe fn __cpp2rust_delete_27(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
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
pub unsafe fn __cpp2rust_delete_28(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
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
pub unsafe fn __cpp2rust_copied_29(
    __return: *mut CxxAllocator<(libc::c_char, libc::c_char)>,
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_30(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_31(
    __return: *mut CxxAllocator<(i32, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_32(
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
pub unsafe fn __cpp2rust_copied_33(
    __return: *mut CxxAllocator<libc::c_char>,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_34(
    a: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    let b = b.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_35(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_36(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_37(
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
pub unsafe fn __cpp2rust_same_allocator_38(
    a: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    b: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<libc::c_char>;
    let b = b.as_ptr() as *const CxxAllocator<libc::c_char>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_39(
    a: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    let b = b.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_40(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_41(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_42(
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
pub unsafe fn __cpp2rust_takes_memory_43(
    a: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    b: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<libc::c_char>;
    let b = b.as_ptr() as *const CxxAllocator<libc::c_char>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_44(
    allocator: LvalueRef<CxxAllocator<(libc::c_char, libc::c_char)>>,
    other: LvalueRef<CxxAllocator<(libc::c_char, libc::c_char)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(libc::c_char, libc::c_char)>;
    let other = other.as_ptr() as *mut CxxAllocator<(libc::c_char, libc::c_char)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_46(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_47(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_48(
    allocator: LvalueRef<CxxAllocator<libc::c_char>>,
    other: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let other = other.as_ptr() as *mut CxxAllocator<libc::c_char>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_49(
    a: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    b: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<libc::c_char>;
    let b = b.as_ptr() as *const CxxAllocator<libc::c_char>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_50(
    allocator: LvalueRef<CxxAllocator<(libc::c_char, libc::c_char)>>,
    other: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(libc::c_char, libc::c_char)>;
    let other = other.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_51(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_52(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<CxxAllocator<libc::c_char>>,
    other: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let other = other.as_ptr() as *const CxxAllocator<libc::c_char>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_char_ {
    __empty: EmptyObject,
}
impl std_equal_to_char_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<libc::c_char>>,
        b: LvalueRef<Const<libc::c_char>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_char_;
        let a = a.as_ptr() as *const libc::c_char;
        let b = b.as_ptr() as *const libc::c_char;
        return ((*a) as i32) == ((*b) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_void_ {
    __empty: EmptyObject,
}
impl std_greater_void_ {
    pub unsafe fn operator_call_1_struct_std_pair_int__class_std_basic_string_char____ref_struct_std_pair_int__class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<(i32, Vec<libc::c_char>)>,
        b: LvalueRef<(i32, Vec<libc::c_char>)>,
    ) -> bool {
        let this = this.as_ptr() as *const std_greater_void_;
        let a = a.as_ptr() as *mut (i32, Vec<libc::c_char>);
        let b = b.as_ptr() as *mut (i32, Vec<libc::c_char>);
        return LessThanComparable::is_less((b).bind_lvalue_const(), (a).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_int_ {
    __empty: EmptyObject,
}
impl std_greater_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_greater_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) > (*b);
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
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_char__char_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_char__char_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(libc::c_char, libc::c_char)>>,
    ) -> LvalueRef<Const<libc::c_char>> {
        let value = value.as_ptr() as *const (libc::c_char, libc::c_char);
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
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_char__char__,
    pub __allocator_: *mut CxxAllocator<(libc::c_char, libc::c_char)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(libc::c_char, libc::c_char)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(libc::c_char, libc::c_char)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_char__char__  = ( * this ) . __node_ ; __cpp2rust_delete_24 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_25 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    pub __allocator_: *mut CxxAllocator<(i32, Vec<libc::c_char>)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_26 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_27(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__char___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char____ { position : <std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__char____std_pair_const_char__char___std_allocator_std_pair_const_char__char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_char__false_ {
    pub __slots_: *mut *mut libc::c_char,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_char__false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut libc::c_char,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_char__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_char__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_char__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_char__false_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_char__true_ {
    pub __slots_: *mut *mut libc::c_char,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_char__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut libc::c_char,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_char__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_char__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_char__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_char__true_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        let mut old: std___cpp2rust_deque_iterator_int__false_ = *this;
        (*this).__position_.prefix_inc();
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std___cpp2rust_deque_iterator_int__false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_deque_iterator_int__false_ {
                __slots_: std::ptr::null_mut(),
                __mask_: 0_usize,
                __position_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_sub_55(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> isize {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return (((*a).__position_).wrapping_sub((*b).__position_)) as isize;
}
pub unsafe fn operator_eq_56(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_ne_57(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_58(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_char__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_char__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_char__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_char__true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_59(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_char__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_char__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_char__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_char__false_;
    return ((*a).__position_) != ((*b).__position_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_char__std_allocator_char__ {
    slots_: *mut *mut libc::c_char,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<libc::c_char>,
}
impl std_deque_char__std_allocator_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_char__std_allocator_char__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_char__std_allocator_char__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_33(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_char__true_ =
                std_deque_char__std_allocator_char__::begin_20(LvalueRef::bind(
                    &raw const (*other),
                ));
            let _last: std___cpp2rust_deque_iterator_char__true_ =
                std_deque_char__std_allocator_char__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_char__std_allocator_char__::__append_70_class_std___cpp2rust_deque_iterator_char__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_char__std_allocator_char__>,
    ) {
        let other = other.as_ptr() as *mut std_deque_char__std_allocator_char__;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_char__false_ {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        return std_deque_char__std_allocator_char__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_char__true_ {
        let this = this.as_ptr() as *const std_deque_char__std_allocator_char__;
        return std_deque_char__std_allocator_char__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_char__false_ {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        return {
            let _index: usize = (*this).size_;
            std_deque_char__std_allocator_char__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_char__true_ {
        let this = this.as_ptr() as *const std_deque_char__std_allocator_char__;
        return {
            let _index: usize = (*this).size_;
            std_deque_char__std_allocator_char__::__const_iterator(LvalueRef::bind(this), _index)
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_deque_char__std_allocator_char__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_char__std_allocator_char__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut libc::c_char)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<libc::c_char>>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let value = value.as_ptr() as *const libc::c_char;
        {
            let __object = this;
            let _value: *mut libc::c_char =
                std_deque_char__std_allocator_char__::__new_63_const_char_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(value),
                );
            std_deque_char__std_allocator_char__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<libc::c_char>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let value = value.as_ptr() as *mut libc::c_char;
        {
            let __object = this;
            let _value: *mut libc::c_char = std_deque_char__std_allocator_char__::__new_63_char(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_char__std_allocator_char__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut libc::c_char = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_char__std_allocator_char__::__delete(LvalueRef::bind(this), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        {
            let _value: *mut libc::c_char = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_char__std_allocator_char__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_char__std_allocator_char__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut libc::c_char) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        __cpp2rust_delete_23(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_char__std_allocator_char__>,
    ) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let other = other.as_ptr() as *mut std_deque_char__std_allocator_char__;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_char__std_allocator_char__>,
    ) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let other = other.as_ptr() as *mut std_deque_char__std_allocator_char__;
        if {
            let _a: *const CxxAllocator<libc::c_char> = &(*this).allocator_;
            let _b: *const CxxAllocator<libc::c_char> = &(*other).allocator_;
            __cpp2rust_same_allocator_38(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_char__std_allocator_char__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_char__false_ =
                    std_deque_char__std_allocator_char__::begin_19(LvalueRef::bind(
                        &raw mut (*other),
                    ));
                'loop_: while {
                    temporary!(__tmp_8: std___cpp2rust_deque_iterator_char__false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_char__false_ = &position;
                        temporary!(
                            __tmp_8 = std_deque_char__std_allocator_char__::end_22(
                                LvalueRef::bind(&raw mut (*other)),
                            )
                        );
                        operator_ne_59(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
                    }
                } {
                    'for_body: {
                        std_deque_char__std_allocator_char__::push_back_46(
                            LvalueRef::bind(this),
                            RvalueRef::bind(
                                &mut (*((std___cpp2rust_deque_iterator_char__false_::operator_deref(
                                    LvalueRef::bind(&raw const position),
                                ))
                                .as_ptr()
                                    as *mut libc::c_char)),
                            ),
                        );
                    }
                    std___cpp2rust_deque_iterator_char__false_::operator_inc_7(LvalueRef::bind(
                        &raw mut position,
                    ));
                }
            }
            std_deque_char__std_allocator_char__::clear(LvalueRef::bind(&raw mut (*other)));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_char__false_ {
        let this = this.as_ptr() as *const std_deque_char__std_allocator_char__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_char__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_char__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_char__true_ {
        let this = this.as_ptr() as *const std_deque_char__std_allocator_char__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_char__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_char__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut libc::c_char = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut libc::c_char]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut libc::c_char>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut libc::c_char) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        std_deque_char__std_allocator_char__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_char__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_char__true_,
        mut last: std___cpp2rust_deque_iterator_char__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_char__true_ = &first;
                operator_ne_58(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            (*((std_deque_char__std_allocator_char__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut libc::c_char)) =
                *((std___cpp2rust_deque_iterator_char__true_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *const libc::c_char);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_char__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_char__std_allocator_char__::pop_back(LvalueRef::bind(this));
        }
        std_deque_char__std_allocator_char__::__append_70_class_std___cpp2rust_deque_iterator_char__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    unsafe fn __new_63_const_char_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<libc::c_char>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let args = args.as_ptr() as *const libc::c_char;
        return __cpp2rust_new_element_19(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_char(
        this: LvalueRef<Self>,
        args: RvalueRef<libc::c_char>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let args = args.as_ptr() as *mut libc::c_char;
        return __cpp2rust_new_element_22(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_char__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_char__true_,
        mut last: std___cpp2rust_deque_iterator_char__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_char__true_ = &first;
            operator_ne_58(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_char__std_allocator_char__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_char__true_::operator_deref(
                        LvalueRef::bind(&raw const first),
                    ))
                    .as_ptr() as *const libc::c_char)),
                ),
            );
            std___cpp2rust_deque_iterator_char__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_char__std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        std_deque_char__std_allocator_char__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut libc::c_char>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_char__std_allocator_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_char__std_allocator_char__>>,
    ) -> LvalueRef<std_deque_char__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let other = other.as_ptr() as *const std_deque_char__std_allocator_char__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<libc::c_char> = &(*this).allocator_;
                let _b: *const CxxAllocator<libc::c_char> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_char__std_allocator_char__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<libc::c_char> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<libc::c_char> = &(*other).allocator_;
                __cpp2rust_copy_allocator_54(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_char__true_ =
                    std_deque_char__std_allocator_char__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_char__true_ =
                    std_deque_char__std_allocator_char__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_char__std_allocator_char__::assign_15_class_std___cpp2rust_deque_iterator_char__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_char__std_allocator_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_char__std_allocator_char__>,
    ) -> LvalueRef<std_deque_char__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_deque_char__std_allocator_char__;
        let other = other.as_ptr() as *mut std_deque_char__std_allocator_char__;
        if (this) != (other) {
            std_deque_char__std_allocator_char__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<libc::c_char> = &(*this).allocator_;
                let _b: *const CxxAllocator<libc::c_char> = &(*other).allocator_;
                __cpp2rust_takes_memory_43(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<libc::c_char> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<libc::c_char> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_48(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_char__std_allocator_char__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_char__std_allocator_char__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
        mut last: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_deque_int__std_allocator_int__::__append_70_class_std_reverse_iterator_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____ ( LvalueRef::bind(this ) , first .clone() , last .clone() , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_front_49(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_front(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let _value: *mut i32 = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_28(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __link_front(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*this).first_.prefix_dec();
        (*(*this)
            .slots_
            .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize)) =
            value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_20(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_element_21(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std_reverse_iterator_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____(
        this: LvalueRef<Self>,
        mut first : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
        mut last : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & first ;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_int__std_allocator_int__::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut i32 ) ) ) , ) ;
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_char_ {
    __empty: EmptyObject,
}
impl std_hash_char_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: libc::c_char) -> usize {
        let this = this.as_ptr() as *const std_hash_char_;
        return value as usize;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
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
impl std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(libc::c_char, libc::c_char)>>,
    ) {
        let args = args.as_ptr() as *const (libc::c_char, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(libc::c_char, libc::c_char)>) {
        let args = args.as_ptr() as *mut (libc::c_char, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(libc::c_char, libc::c_char)>) {
        let args = args.as_ptr() as *mut (libc::c_char, libc::c_char);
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
pub struct std___cpp2rust_hash_node_std_pair_const_char__char__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (libc::c_char, libc::c_char),
}
pub unsafe fn __cpp2rust_next_bucket_count_60(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_61))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_62))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_62))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(libc::c_char, libc::c_char)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__char___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_char__char__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_char__char__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_char__char___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_char__char___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, libc::c_char);
    type Pointer = *mut (libc::c_char, libc::c_char);
    type Reference = LvalueRef<(libc::c_char, libc::c_char)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *const (libc::c_char, libc::c_char) {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__char___true_;
        return (&raw mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_hash_node_std_pair_const_char__char__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_char__char__))
            .value as *mut (libc::c_char, libc::c_char))
            .cast_const();
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, libc::c_char);
    type Pointer = *const (libc::c_char, libc::c_char);
    type Reference = LvalueRef<Const<(libc::c_char, libc::c_char)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_63(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__char___true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_64(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__char___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_char__char___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_char__char___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_char__char___false_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, libc::c_char);
    type Pointer = *mut (libc::c_char, libc::c_char);
    type Reference = LvalueRef<(libc::c_char, libc::c_char)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_char__char___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_char__char___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_char__char___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_char__char___true_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, libc::c_char);
    type Pointer = *const (libc::c_char, libc::c_char);
    type Reference = LvalueRef<Const<(libc::c_char, libc::c_char)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_char_,
    equal_: std_equal_to_char_,
    allocator_: CxxAllocator<(libc::c_char, libc::c_char)>,
}
impl std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<(libc::c_char, libc::c_char)> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_char_ >>, equal: LvalueRef<Const<std_equal_to_char_ >>, allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(libc::c_char, libc::c_char)>  ; let hash =  hash.as_ptr() as *const std_hash_char_  ; let equal =  equal.as_ptr() as *const std_equal_to_char_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const (libc::c_char, libc::c_char)  = (  * values   ).begin() ; let _last: *const (libc::c_char, libc::c_char)  = (  * values   ).end() ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__insert_all_80_const_struct_std_pair_const_char__char__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_29 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn end_25 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_char__char___false_, bool) , value: LvalueRef<Const<(libc::c_char, libc::c_char) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let value =  value.as_ptr() as *const (libc::c_char, libc::c_char)  ; { let mut code : usize = std_hash_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const libc::c_char )   , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__find_91_char ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const libc::c_char   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_char__char__  = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__new_77_const_struct_std_pair_const_char__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_61 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<libc::c_char >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let key =  key.as_ptr() as *const libc::c_char  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___true_::constructor_2(&raw mut __v,  base_ptr!(  { let __object = this ; let _key: *const libc::c_char  = key ; let _code: usize  = std_hash_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * key   , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__find_91_char ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; __cpp2rust_delete_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; if   { let _a: *const CxxAllocator<(libc::c_char, libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(libc::c_char, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_9: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_char__char___false_  = & position ; temporary!(__tmp_9 = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_64 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_9 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_char__char___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_char__char__  = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__new_77_struct_std_pair_const_char__char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (libc::c_char, libc::c_char) ) ) ) , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<libc::c_char >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__char__, __base) as *const std___cpp2rust_hash_node_std_pair_const_char__char__ ) ) . value ) , ) ).as_ptr() as *const libc::c_char   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__char__, __base) as *const std___cpp2rust_hash_node_std_pair_const_char__char__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_60 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_char__char___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let mut code : usize = std_hash_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const libc::c_char )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__find_91_char ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_char__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const libc::c_char   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__char___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__char__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__char__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__new_77_struct_std_pair_const_char__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__char__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__char__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__char__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__char__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_const_struct_std_pair_const_char__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(libc::c_char, libc::c_char) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let args =  args.as_ptr() as *const (libc::c_char, libc::c_char)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_char__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(libc::c_char, libc::c_char) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let args =  args.as_ptr() as *mut (libc::c_char, libc::c_char)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_char__char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(libc::c_char, libc::c_char) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let args =  args.as_ptr() as *mut (libc::c_char, libc::c_char)  ; return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_80_const_struct_std_pair_const_char__char__ptr ( this: LvalueRef<Self> , mut first : *const (libc::c_char, libc::c_char) , mut last : *const (libc::c_char, libc::c_char) , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_char__char___false_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_91_char ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<libc::c_char >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__char__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let key =  key.as_ptr() as *const libc::c_char  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__char__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__char__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__char__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const libc::c_char   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(libc::c_char, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(libc::c_char, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_50 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(libc::c_char, libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(libc::c_char, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(libc::c_char, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(libc::c_char, libc::c_char)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_61: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_62: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ { pub __base : std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_ , }
impl std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___  ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___  ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(libc::c_char, libc::c_char)> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_char_ >>, __a3: LvalueRef<Const<std_equal_to_char_ >>, __a4: LvalueRef<Const<CxxAllocator<(libc::c_char, libc::c_char)> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(libc::c_char, libc::c_char)>  ; let __a2 =  __a2.as_ptr() as *const std_hash_char_  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_char_  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<(libc::c_char, libc::c_char)>  ; std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    stream_: *mut Stream,
    delimiter_: *const libc::c_char,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<Stream>,
        mut delimiter: *const libc::c_char,
    ) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).delimiter_).write(delimiter);
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        let value = value.as_ptr() as *const i32;
        {
            (*(*this).stream_).put(*value);
        };
        if !(((*this).delimiter_).is_null()) {
            {
                (*(*this).stream_).put_c_str(((*this).delimiter_) as *const libc::c_char);
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ostream_iterator_int__char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let key = key.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key).clone());
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args_0: RvalueRef<u64>,
        args_1: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let args_0 = args_0.as_ptr() as *mut u64;
        let args_1 = args_1.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(((*args_0) as i32, (*args_1).clone()));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
    ) {
        let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, Vec<libc::c_char>)>) {
        let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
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
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
pub unsafe fn __cpp2rust_tree_next_66(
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
pub unsafe fn __cpp2rust_tree_previous_67(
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
pub unsafe fn __cpp2rust_tree_replace_68(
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
pub unsafe fn __cpp2rust_tree_rotate_left_69(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_68(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_70(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_68(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_71(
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
                __cpp2rust_tree_rotate_left_69(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_70(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_70(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_69(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, i32) {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
            .value as *mut (Vec<libc::c_char>, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).__link_ = __cpp2rust_tree_next_66((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_66((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
        (*this).__link_ = __cpp2rust_tree_next_66((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_66((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  ;
        (*this).__link_ = __cpp2rust_tree_previous_67((*this).__link_);
        return LvalueRef::bind(&mut (*this));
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
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_next_66((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        let mut old: std___cpp2rust_tree_iterator_int__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_66((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_72(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_73(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_74(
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
pub unsafe fn operator_ne_75(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_30 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; __cpp2rust_delete_25 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_35 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_10 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_73 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }   } { 'for_body: { { temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_11 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_67 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_71 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { return { temporary!(__tmp_12: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_12, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_12 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_51 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_greater_int_,
    allocator_: CxxAllocator<(i32, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_greater_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_31 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; __cpp2rust_delete_26 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; if   { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_36 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = & position ; temporary!(__tmp_13 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_74 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) }   } { 'for_body: { { temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_14 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
link = if std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) { ( * link ) . left } else { ( * link ) . right } ;
} return parent ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_71 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; { return   { let __object = this ; let _parent: *mut std___cpp2rust_tree_link  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = node ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__attach ( LvalueRef::bind(__object) , _parent , _node , ) }   ;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; { let key : *const i32 =  (std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ;
;
;
let mut next : *mut std___cpp2rust_tree_link = hint . __link_ ;
;
;
if (   ( next ) != ( ( * this ) . header_ )   ) && ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( next ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { next = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
} else if (   ( next ) != ( ( * ( * this ) . header_ ) . left )   ) && ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( __cpp2rust_tree_previous_67 ( next , ) ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { next = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__upper_bound_82_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
} let mut left : bool = if   ( next ) == ( ( * this ) . header_ )   {   ( ( * this ) . size_ ) == ( 0_usize )   } else { ( ( * next ) . left ).is_null() } ;
;
;
  { let _parent: *mut std___cpp2rust_tree_link  = if left { next } else { __cpp2rust_tree_previous_67 ( next , ) } ; let _left: bool  = left ; __cpp2rust_tree_insert_71 ( ( * this ) . header_ , _parent , _left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) }   ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn emplace_45_unsigned_long_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args_0: RvalueRef<u64 >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let args_0 =  args_0.as_ptr() as *mut u64  ; let args_1 =  args_1.as_ptr() as *const Vec<libc::c_char>  ; return   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_77_unsigned_long_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_node ( LvalueRef::bind(__object) , _node , ) }   ;
} unsafe fn __new_77_unsigned_long_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<u64 >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let args_0 =  args_0.as_ptr() as *mut u64  ; let args_1 =  args_1.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let args =  args.as_ptr() as *const (i32, Vec<libc::c_char>)  ; return __cpp2rust_new_node_15 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let args =  args.as_ptr() as *mut (i32, Vec<libc::c_char>)  ; return __cpp2rust_new_node_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_52 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_41 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_46 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<i32> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<i32>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const i32  = (  * values   ).begin() ; let _last: *const i32  = (  * values   ).end() ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_43_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_32 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { return { temporary!(__tmp_15: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_15, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_15 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_delete_27 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_16: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_16 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_75 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_67 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_71 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { return { temporary!(__tmp_17: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_17, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_17 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : *const i32 , mut last : *const i32 , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while   ( first ) != ( last )   { {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_17 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_42 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_47 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___int__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_18: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_18, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::try_emplace_10 ( LvalueRef::bind(this ) , &raw mut __tmp_18 , LvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_10 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::__try_emplace_18_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_19: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  =   { temporary!(__tmp_19 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_19 ) , LvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_multimap_int__std_basic_string_char___std_greater_int___value_compare {
    compare_: std_greater_int_,
}
impl std_multimap_int__std_basic_string_char___std_greater_int___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ , }
impl std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____  ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Item_ {
    __empty: EmptyObject,
}
impl std_default_delete_Item_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Item) {
        let this = this.as_ptr() as *const std_default_delete_Item_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Item>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut Item;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Discounted_ {
    __empty: EmptyObject,
}
impl std_default_delete_Discounted_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Discounted) {
        let this = this.as_ptr() as *const std_default_delete_Discounted_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Discounted>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Item;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Bundle_ {
    __empty: EmptyObject,
}
impl std_default_delete_Bundle_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Bundle) {
        let this = this.as_ptr() as *const std_default_delete_Bundle_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Bundle>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Item;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Item,
        _a1: LvalueRef<std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut Item,
        _a1: LvalueRef<std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        mut p: *mut Item,
        _a1: LvalueRef<std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub pointer_: *mut Item,
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Item) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Item) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_;
        let mut deleter: std_default_delete_Item_ = <std_default_delete_Item_>::default();
        std_default_delete_Item_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_ {
    pub pointer_: *mut Discounted,
}
impl std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Discounted) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Discounted) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_;
        let mut deleter: std_default_delete_Discounted_ =
            <std_default_delete_Discounted_>::default();
        std_default_delete_Discounted_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_ {
    pub pointer_: *mut Bundle,
}
impl std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Bundle) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Bundle) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_;
        let mut deleter: std_default_delete_Bundle_ = <std_default_delete_Bundle_>::default();
        std_default_delete_Bundle_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Item) {
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Discounted__std_default_delete_Discounted__>,
    ) {
        let other =
            other.as_ptr() as *mut std_unique_ptr_Discounted__std_default_delete_Discounted__;
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_4_1(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Discounted__std_default_delete_Discounted__::release(
                    LvalueRef::bind(&raw mut (*other)),
                ),
                __base
            ) as *mut Item,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub unsafe fn constructor_7_3(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Bundle__std_default_delete_Bundle__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Bundle__std_default_delete_Bundle__;
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_4_3(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Bundle__std_default_delete_Bundle__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Item,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Item__std_default_delete_Item__ {
    data_: std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_,
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Item__std_default_delete_Item__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Item__std_default_delete_Item__;
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_4_2(
            &raw mut (*this).data_,
            std_unique_ptr_Item__std_default_delete_Item__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Item {
        let this = this.as_ptr() as *const std_unique_ptr_Item__std_default_delete_Item__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Item {
        let this = this.as_ptr() as *mut std_unique_ptr_Item__std_default_delete_Item__;
        let mut p: *mut Item = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Item__std_default_delete_Item__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Item__std_default_delete_Item__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Item = (*this).data_.pointer_;
                std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Discounted) {
        std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    data_: std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_,
}
impl std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Discounted {
        let this = this.as_ptr() as *mut std_unique_ptr_Discounted__std_default_delete_Discounted__;
        let mut p: *mut Discounted = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Discounted__std_default_delete_Discounted__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Discounted = (*this).data_.pointer_;
                std___unique_ptr_data_Discounted_ptr__std_default_delete_Discounted___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Bundle) {
        std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    data_: std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_,
}
impl std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Bundle {
        let this = this.as_ptr() as *mut std_unique_ptr_Bundle__std_default_delete_Bundle__;
        let mut p: *mut Bundle = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Bundle__std_default_delete_Bundle__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Bundle = (*this).data_.pointer_;
                std___unique_ptr_data_Bundle_ptr__std_default_delete_Bundle___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_76(
    __return: *mut std_unique_ptr_Item__std_default_delete_Item__,
    args: LvalueRef<Const<Item>>,
) {
    let args = args.as_ptr() as *const Item;
    std_unique_ptr_Item__std_default_delete_Item__::constructor_3_1(__return, {
        let __p: *mut Item = Box::leak(Box::new(<Item>::zero_init()));
        Item::constructor_2(__p, LvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_77(
    __return: *mut std_unique_ptr_Discounted__std_default_delete_Discounted__,
    args: LvalueRef<Const<Discounted>>,
) {
    let args = args.as_ptr() as *const Discounted;
    std_unique_ptr_Discounted__std_default_delete_Discounted__::constructor_3_1(__return, {
        let __p: *mut Discounted = Box::leak(Box::new(<Discounted>::zero_init()));
        Discounted::constructor_3(__p, LvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn make_unique_78(
    __return: *mut std_unique_ptr_Bundle__std_default_delete_Bundle__,
    args: LvalueRef<Const<Bundle>>,
) {
    let args = args.as_ptr() as *const Bundle;
    std_unique_ptr_Bundle__std_default_delete_Bundle__::constructor_3_1(__return, {
        let __p: *mut Bundle = Box::leak(Box::new(<Bundle>::zero_init()));
        Bundle::constructor_2(__p, LvalueRef::bind(args));
        __p
    });
    return;
}
impl std_shared_ptr_Item_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Item) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_Item_::__new_block_39_class_Item(
            p, FalseType,
        ));
        std_shared_ptr_Item_::__share_this_43_class_Item(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_Item_ {
    pub unsafe fn constructor_12_2(this: *mut Self, other: RvalueRef<std_shared_ptr_Discounted_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_Discounted_;
        (&raw mut (*this).pointer_).write(base_ptr!((*other).pointer_, __base) as *mut Item);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_Item_ {
    pub unsafe fn constructor_12_3(this: *mut Self, other: RvalueRef<std_shared_ptr_Bundle_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_Bundle_;
        (&raw mut (*this).pointer_).write(base_ptr!((*other).pointer_, __base) as *mut Item);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Item_ {
    pointer_: *mut Item,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Item_ {
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_Item_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_Item_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Item_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Item_;
        let other = other.as_ptr() as *mut std_shared_ptr_Item_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Item> {
        let this = this.as_ptr() as *const std_shared_ptr_Item_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Item {
        let this = this.as_ptr() as *const std_shared_ptr_Item_;
        return (*this).pointer_;
    }
    unsafe fn __new_block_39_class_Item(
        mut p: *mut Item,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<Item>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Item_ =
                        Box::leak(Box::new(<std___pointer_block_Item_>::zero_init()));
                    std___pointer_block_Item_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = __p as *mut Item;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_Item_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Item,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Item_;
    }
    unsafe fn __share_this_43_class_Item(this: LvalueRef<Self>, mut p: *mut Item) {
        let this = this.as_ptr() as *mut std_shared_ptr_Item_;
        std_shared_ptr_Item_::__share_42_class_Item_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_Item_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Item_;
        std___control_block::release((*this).block_);
    }
}
impl MoveAssignable for std_shared_ptr_Item_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Item_>,
    ) -> LvalueRef<std_shared_ptr_Item_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Item_;
        let other = other.as_ptr() as *mut std_shared_ptr_Item_;
        {
            temporary!(__tmp_20: std_shared_ptr_Item_ = ZeroInitialization::zero_init());
            std_shared_ptr_Item_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_20,
                        std_shared_ptr_Item_::constructor_11(
                            &raw mut __tmp_20,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_shared_ptr_Discounted_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Discounted) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_Discounted_::__new_block_39_class_Discounted(p, FalseType),
        );
        std_shared_ptr_Discounted_::__share_this_43_class_Discounted(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Discounted_ {
    pointer_: *mut Discounted,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Discounted_ {
    unsafe fn __new_block_39_class_Discounted(
        mut p: *mut Discounted,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Discounted>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Discounted_ =
                        Box::leak(Box::new(<std___pointer_block_Discounted_>::zero_init()));
                    std___pointer_block_Discounted_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base) as *mut Item;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_Discounted_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Discounted,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Discounted_;
    }
    unsafe fn __share_this_43_class_Discounted(this: LvalueRef<Self>, mut p: *mut Discounted) {
        let this = this.as_ptr() as *mut std_shared_ptr_Discounted_;
        std_shared_ptr_Discounted_::__share_42_class_Discounted_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_Discounted_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Discounted_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_Bundle_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Bundle) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_Bundle_::__new_block_39_class_Bundle(
            p, FalseType,
        ));
        std_shared_ptr_Bundle_::__share_this_43_class_Bundle(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_Bundle_ {
    pointer_: *mut Bundle,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Bundle_ {
    unsafe fn __new_block_39_class_Bundle(
        mut p: *mut Bundle,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Bundle>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Bundle_ =
                        Box::leak(Box::new(<std___pointer_block_Bundle_>::zero_init()));
                    std___pointer_block_Bundle_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        let __p = base_ptr!(__p, __base) as *mut Item;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_Bundle_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Bundle,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Bundle_;
    }
    unsafe fn __share_this_43_class_Bundle(this: LvalueRef<Self>, mut p: *mut Bundle) {
        let this = this.as_ptr() as *mut std_shared_ptr_Bundle_;
        std_shared_ptr_Bundle_::__share_42_class_Bundle_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_Bundle_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Bundle_;
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_Item_ {
    pub __base: std___control_block,
    pointer_: *mut Item,
}
impl std___pointer_block_Item_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Item_>(c"St15__pointer_blockI4ItemE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Item_, __base)
                as *mut std___pointer_block_Item_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Item_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Item_, __base)
                as *mut std___pointer_block_Item_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Item_, __base)
                as *mut std___pointer_block_Item_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Item_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Item_,
                __base
            )
                as *mut std___pointer_block_Item_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Item_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Item_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Item_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Item_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Item_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Item_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Item_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Item_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Item) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Item_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Item_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = __p as *mut Item;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_Item_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Item_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Item_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Item_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Item_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Item_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_Discounted_ {
    pub __base: std___control_block,
    pointer_: *mut Discounted,
}
impl std___pointer_block_Discounted_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Discounted_>(
            c"St15__pointer_blockI10DiscountedE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Discounted_, __base)
                as *mut std___pointer_block_Discounted_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Discounted_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Discounted_, __base)
                as *mut std___pointer_block_Discounted_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Discounted_, __base)
                as *mut std___pointer_block_Discounted_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Discounted_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Discounted_,
                __base
            )
                as *mut std___pointer_block_Discounted_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Discounted_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Discounted_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Discounted_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Discounted_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Discounted_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Discounted_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Discounted_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Discounted_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Discounted) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Discounted_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Discounted_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Item;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_Discounted_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Discounted_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Discounted_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Discounted_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Discounted_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_Discounted_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_Bundle_ {
    pub __base: std___control_block,
    pointer_: *mut Bundle,
}
impl std___pointer_block_Bundle_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Bundle_>(c"St15__pointer_blockI6BundleE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Bundle_, __base)
                as *mut std___pointer_block_Bundle_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Bundle_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Bundle_, __base)
                as *mut std___pointer_block_Bundle_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Bundle_, __base)
                as *mut std___pointer_block_Bundle_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Bundle_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Bundle_,
                __base
            )
                as *mut std___pointer_block_Bundle_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Bundle_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Bundle_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Bundle_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Bundle_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Bundle_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Bundle_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Bundle_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Bundle_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Bundle) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Bundle_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Bundle_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Item;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_Bundle_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Bundle_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Bundle_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Bundle_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Bundle_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Bundle_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Item_ {}
impl std_shared_ptr_Item_ {}
impl std_shared_ptr_Item_ {}
impl std_shared_ptr_Discounted_ {}
impl std_shared_ptr_Bundle_ {}
pub unsafe fn make_shared_79(
    __return: *mut std_shared_ptr_Item_,
    args_0: *const [libc::c_char; 4],
    args_1: RvalueRef<Money>,
) {
    let args_1 = args_1.as_ptr() as *mut Money;
    let mut p: *mut Item = {
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __p: *mut Item = Box::leak(Box::new(<Item>::zero_init()));
            Item::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_21 = {
                        let mut __tmp_22 = { (*args_0).as_ptr() };
                        std::slice::from_raw_parts(
                            __tmp_22,
                            (0..).take_while(|&i| *(__tmp_22).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
                *args_1,
            );
            __p
        }
    };
    std_shared_ptr_Item_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_80(
    __return: *mut std_shared_ptr_Discounted_,
    args_0: *const [libc::c_char; 5],
    args_1: RvalueRef<Money>,
    args_2: RvalueRef<i32>,
) {
    let args_1 = args_1.as_ptr() as *mut Money;
    let args_2 = args_2.as_ptr() as *mut i32;
    let mut p: *mut Discounted = {
        temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __p: *mut Discounted = Box::leak(Box::new(<Discounted>::zero_init()));
            Discounted::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_23 = {
                        let mut __tmp_24 = { (*args_0).as_ptr() };
                        std::slice::from_raw_parts(
                            __tmp_24,
                            (0..).take_while(|&i| *(__tmp_24).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
                *args_1,
                *args_2,
            );
            __p
        }
    };
    std_shared_ptr_Discounted_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_81(__return: *mut std_shared_ptr_Bundle_, args: LvalueRef<Bundle>) {
    let args = args.as_ptr() as *mut Bundle;
    let mut p: *mut Bundle = {
        let __p: *mut Bundle = Box::leak(Box::new(<Bundle>::zero_init()));
        Bundle::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
    std_shared_ptr_Bundle_::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__
{
    c: CxxVector<(i32, Vec<libc::c_char>)>,
    comp: std_greater_void_,
}
impl std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__ { pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct( &raw mut (*this).c , ()) ;
(&raw mut (*this).comp).write(<std_greater_void_ >::default() ); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__  ; return (( * this ) . c ).empty() ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__  ; return (( * this ) . c ).size() ;
} pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(i32, Vec<libc::c_char>) >> { let this =  this.as_ptr() as *const std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__  ; return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<(i32, Vec<libc::c_char>) >, ) { let this =  this.as_ptr() as *mut std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__  ; let value =  value.as_ptr() as *mut (i32, Vec<libc::c_char>)  ; CxxVector::push_back((& mut ( * this ) . c ).bind_lvalue(), (value ).bind_rvalue()) ;
{ temporary!(__tmp_25: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());temporary!(__tmp_26: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());  { temporary!(__tmp_25 = (( * this ) . c ).begin() ); temporary!(__tmp_26 = (( * this ) . c ).end() ); let _comp: std_greater_void_  = ( * this ) . comp ; push_heap_82 ( ParameterObject::bind(& mut __tmp_25) , ParameterObject::bind(& mut __tmp_26) , _comp , ) }   } ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__  ; { temporary!(__tmp_27: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());temporary!(__tmp_28: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());  { temporary!(__tmp_27 = (( * this ) . c ).begin() ); temporary!(__tmp_28 = (( * this ) . c ).end() ); let _comp: std_greater_void_  = ( * this ) . comp ; pop_heap_83 ( ParameterObject::bind(& mut __tmp_27) , ParameterObject::bind(& mut __tmp_28) , _comp , ) }   } ;
CxxVector::pop_back((& mut ( * this ) . c ).bind_lvalue()) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__  ; Constructor::construct( &raw mut (*this).c , ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
(&raw mut (*this).comp).write(( * _a0 ) . comp ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<i32>;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_char__std_deque_char__std_allocator_char___ {
    c: std_deque_char__std_allocator_char__,
}
impl std_stack_char__std_deque_char__std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_char__std_allocator_char__::constructor_1(&raw mut (*this).c);
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_stack_char__std_deque_char__std_allocator_char___;
        return std_deque_char__std_allocator_char__::empty(LvalueRef::bind(&raw const (*this).c));
    }
    pub unsafe fn top_11(this: LvalueRef<Self>) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *mut std_stack_char__std_deque_char__std_allocator_char___;
        return LvalueRef::bind(
            (std_deque_char__std_allocator_char__::back_43(LvalueRef::bind(&raw mut (*this).c)))
                .as_ptr() as *mut libc::c_char,
        );
    }
    pub unsafe fn push_13(this: LvalueRef<Self>, value: LvalueRef<Const<libc::c_char>>) {
        let this = this.as_ptr() as *mut std_stack_char__std_deque_char__std_allocator_char___;
        let value = value.as_ptr() as *const libc::c_char;
        std_deque_char__std_allocator_char__::push_back_45(
            LvalueRef::bind(&raw mut (*this).c),
            LvalueRef::bind(value),
        );
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_stack_char__std_deque_char__std_allocator_char___;
        std_deque_char__std_allocator_char__::pop_back(LvalueRef::bind(&raw mut (*this).c));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: LvalueRef<Const<std_stack_char__std_deque_char__std_allocator_char___>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_stack_char__std_deque_char__std_allocator_char___;
        std_deque_char__std_allocator_char__::constructor_7(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_stack_char__std_deque_char__std_allocator_char___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_stack_char__std_deque_char__std_allocator_char___;
        std_deque_char__std_allocator_char__::constructor_9(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
    }
}
pub unsafe fn operator_add_84(mut a: Money, mut b: Money) -> Money {
    return *((Money::operator_add_assign(LvalueRef::bind(&raw mut a), b)).as_ptr() as *mut Money);
}
pub unsafe fn operator_mul_85(mut a: Money, mut n: i32) -> Money {
    return {
        let mut __v: Money = ZeroInitialization::zero_init();
        Money::constructor_2(&raw mut __v, (a.cents_) * (n as i64));
        __v
    };
}
pub unsafe fn operator_lt_86(mut a: Money, mut b: Money) -> bool {
    return (a.cents_) < (b.cents_);
}
pub unsafe fn operator_eq_87(mut a: Money, mut b: Money) -> bool {
    return (a.cents_) == (b.cents_);
}
pub unsafe fn operator_shl_88(os: LvalueRef<Stream>, mut m: Money) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let mut f: libc::c_char = (*os).set_fill(('0' as libc::c_char) as u8) as libc::c_char;
    {
        match ({
            {
                {
                    (*os).put('$' as libc::c_char);
                };
                {
                    (*os).put((m.cents_) / (100_i64));
                }
            };
            {
                (*os).put('.' as libc::c_char);
                &raw mut (*os)
            }
        } as *mut Stream,)
        {
            (__tmp_29,) => {
                (*__tmp_29).put(SetWidth(2));
            }
        };
        {
            (*os).put((m.cents_) % (100_i64));
        }
    };
    (*os).set_fill((f) as u8) as libc::c_char;
    return LvalueRef::bind(os);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Money {
    cents_: i64,
}
impl Money {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut c: i64) {
        (&raw mut (*this).cents_).write(c);
    }
    pub unsafe fn parse(s: LvalueRef<Const<Vec<libc::c_char>>>) -> Money {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        let mut dot: usize = (*s).find_chars(&['.' as libc::c_char], 0_usize);
        let mut whole: i64 = {
            temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_30 = {
                        let __range = (0_usize)
                            ..::std::cmp::min((0_usize).saturating_add(dot), (*s).len() - 1);
                        let mut __tmp1 = (&(*s))[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                );
                stol_89(LvalueRef::bind(&mut __tmp_30), std::ptr::null_mut(), 10)
            }
        };
        let mut frac: i64 = {
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if (dot) == (usize::MAX) {
                0_i64
            } else {
                {
                    temporary!(
                        __tmp_31 = match (temporary!(
                            __tmp_33 = {
                                let mut __tmp2 = {
                                    let mut __tmp_34 = { (dot).wrapping_add(1_usize) };
                                    let __range = (__tmp_34)
                                        ..::std::cmp::min(
                                            (__tmp_34).saturating_add(usize::MAX),
                                            (*s).len() - 1,
                                        );
                                    let mut __tmp1 = (&(*s))[__range].to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c"00".as_ptr(),
                                    (0..).position(|i| *(c"00".as_ptr()).add(i) == 0).unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            }
                        ) as *const Vec<libc::c_char>,)
                        {
                            (__tmp_32,) => {
                                {
                                    let __range = (0_usize)
                                        ..::std::cmp::min(
                                            (0_usize).saturating_add(2_usize),
                                            (*__tmp_32).len() - 1,
                                        );
                                    let mut __tmp1 = (&(*__tmp_32))[__range].to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                }
                            }
                        }
                    );
                    stol_89(LvalueRef::bind(&mut __tmp_31), std::ptr::null_mut(), 10)
                }
            }
        };
        return {
            let mut __v: Money = ZeroInitialization::zero_init();
            Money::constructor_2(&raw mut __v, ((whole) * (100_i64)) + (frac));
            __v
        };
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut o: Money) -> LvalueRef<Money> {
        let this = this.as_ptr() as *mut Money;
        (*this).cents_ += o.cents_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn to_f64(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const Money;
        return ((*this).cents_ as f64) / (100_f64);
    }
}
impl Default for Money {
    fn default() -> Self {
        unsafe { Money { cents_: 0_i64 } }
    }
}
pub unsafe fn operator_literal__usd_90(mut d: u64) -> Money {
    return {
        let mut __v: Money = ZeroInitialization::zero_init();
        Money::constructor_2(&raw mut __v, (d as i64) * (100_i64));
        __v
    };
}
pub unsafe fn operator_shl_92(
    os: LvalueRef<Stream>,
    i: LvalueRef<Const<Item>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let i = i.as_ptr() as *const Item;
    Item::describe_virtual(LvalueRef::bind(&raw const (*i)), LvalueRef::bind(os));
    return LvalueRef::bind(
        &mut (*(({
            let _os: *mut Stream = &mut (*{
                (*os).put_c_str((c" @ ".as_ptr()) as *const libc::c_char);
                &mut (*os)
            });
            operator_shl_88(
                LvalueRef::bind(_os),
                Item::price_virtual(LvalueRef::bind(&raw const (*i))),
            )
        })
        .as_ptr() as *mut Stream)),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Item {
    pub __vptr: VPtr<Item_VTable>,
    id_: i32,
    name_: Vec<libc::c_char>,
    price_: Money,
}
pub struct Item_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Item, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Item),
    pub __destroy: unsafe fn(*mut Item),
    pub price: unsafe fn(LvalueRef<Const<Item>>) -> Money,
    pub clone:
        unsafe fn(LvalueRef<Const<Item>>, *mut std_unique_ptr_Item__std_default_delete_Item__),
    pub describe: unsafe fn(LvalueRef<Const<Item>>, LvalueRef<Stream>),
}
impl Item {
    const __VTABLE_0: Item_VTable = Item_VTable {
        __type: TypeInfo::of::<Item>(c"4Item"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        price: |__this| unsafe { Item::price(LvalueRef::bind(__this.as_ptr() as *const Item)) },
        clone: |__this, __a0| unsafe {
            Item::clone(LvalueRef::bind(__this.as_ptr() as *const Item), __a0)
        },
        describe: |__this, __a0| unsafe {
            Item::describe(LvalueRef::bind(__this.as_ptr() as *const Item), __a0)
        },
    };
    pub unsafe fn price_virtual(this: LvalueRef<Const<Item>>) -> Money {
        let __f = (*(this.as_ptr() as *const Item)).__vptr.get().price;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<Item>>,
        __a0: *mut std_unique_ptr_Item__std_default_delete_Item__,
    ) {
        let __f = (*(this.as_ptr() as *const Item)).__vptr.get().clone;
        __f(this, __a0)
    }
    pub unsafe fn describe_virtual(this: LvalueRef<Const<Item>>, __a0: LvalueRef<Stream>) {
        let __f = (*(this.as_ptr() as *const Item)).__vptr.get().describe;
        __f(this, __a0)
    }
}
impl Item {
    unsafe fn delete_virtual(__p: *mut Item) {
        let __p = __p as *mut Item;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Item {
    unsafe fn destroy_virtual(this: LvalueRef<Item>) {
        let __p = this.as_ptr() as *mut Item;
        let __p = __p as *mut Item;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Item {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        mut p: Money,
    ) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).__vptr).write(VPtr::new(&Item::__VTABLE_0));
        (&raw mut (*this).id_)
            .write(*(*std::cell::LazyCell::force_mut(&mut *&raw mut next__91)).prefix_inc());
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*n), vec![0]));
        (&raw mut (*this).price_).write(p);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Item>>) {
        let _a0 = _a0.as_ptr() as *const Item;
        (&raw mut (*this).__vptr).write(VPtr::new(&Item::__VTABLE_0));
        (&raw mut (*this).id_).write((*_a0).id_);
        (&raw mut (*this).name_).write(((*_a0).name_).clone());
        (&raw mut (*this).price_).write((*_a0).price_);
    }
    pub unsafe fn price(this: LvalueRef<Const<Self>>) -> Money {
        let this = this.as_ptr() as *const Item;
        return (*this).price_;
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_unique_ptr_Item__std_default_delete_Item__,
    ) {
        let this = this.as_ptr() as *const Item;
        make_unique_76(__return, LvalueRef::bind(&(*this)));
        return;
    }
    pub unsafe fn describe(this: LvalueRef<Const<Self>>, os: LvalueRef<Stream>) {
        let this = this.as_ptr() as *const Item;
        let os = os.as_ptr() as *mut Stream;
        {
            {
                {
                    {
                        (*os).put('#' as libc::c_char);
                    };
                    {
                        (*os).put((*this).id_);
                    }
                };
                {
                    (*os).put(' ' as libc::c_char);
                }
            };
            {
                (*os).put_str(&string_bytes(&(*this).name_));
            }
        };
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const Item;
        return LvalueRef::bind(&(*this).name_);
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Item;
        return (*this).id_;
    }
}
impl Destructible for Item {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Item;
        (&raw mut (*this).__vptr).write(VPtr::new(&Item::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut next__91: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Discounted {
    pub __base: Item,
    pct_: i32,
}
impl Discounted {
    const __VTABLE_0: Item_VTable = Item_VTable {
        __type: TypeInfo::of::<Discounted>(c"10Discounted"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Discounted, __base) as *mut Discounted;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Discounted>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Discounted, __base) as *mut Discounted;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Discounted, __base) as *mut Discounted;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        price: |__this| unsafe {
            Discounted::price(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const Item,
                Discounted,
                __base
            ) as *const Discounted))
        },
        clone: |__this, __a0| unsafe {
            Discounted::clone(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Item, Discounted, __base)
                        as *const Discounted,
                ),
                __a0,
            )
        },
        describe: |__this, __a0| unsafe {
            Discounted::describe(
                LvalueRef::bind(
                    derived_ptr!(__this.as_ptr() as *const Item, Discounted, __base)
                        as *const Discounted,
                ),
                __a0,
            )
        },
    };
    pub unsafe fn price_virtual(this: LvalueRef<Const<Discounted>>) -> Money {
        Item::price_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Discounted, __base) as *const Item,
        ))
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<Discounted>>,
        __a0: *mut std_unique_ptr_Item__std_default_delete_Item__,
    ) {
        Item::clone_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Discounted, __base) as *const Item),
            __a0,
        )
    }
    pub unsafe fn describe_virtual(this: LvalueRef<Const<Discounted>>, __a0: LvalueRef<Stream>) {
        Item::describe_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Discounted, __base) as *const Item),
            __a0,
        )
    }
}
impl Discounted {
    unsafe fn delete_virtual(__p: *mut Discounted) {
        let __p = base_ptr!(__p, __base) as *mut Item;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Discounted {
    unsafe fn destroy_virtual(this: LvalueRef<Discounted>) {
        let __p = this.as_ptr() as *mut Discounted;
        let __p = base_ptr!(__p, __base) as *mut Item;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Discounted {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        mut p: Money,
        mut pct: i32,
    ) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        {
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Item::constructor_1(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(__tmp_35 = std::mem::replace(&mut (*n), vec![0]))),
                p,
            )
        };
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Discounted::__VTABLE_0));
        (&raw mut (*this).pct_).write(pct);
    }
    pub unsafe fn price(this: LvalueRef<Const<Self>>) -> Money {
        let this = this.as_ptr() as *const Discounted;
        return {
            let mut __v: Money = ZeroInitialization::zero_init();
            Money::constructor_2(
                &raw mut __v,
                (((Money::to_f64(LvalueRef::bind(&raw const (*this).__base.price_)))
                    * (((100) - ((*this).pct_)) as f64))
                    + (0.5_f64)) as i64,
            );
            __v
        };
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_unique_ptr_Item__std_default_delete_Item__,
    ) {
        let this = this.as_ptr() as *const Discounted;
        {
            temporary!(__tmp_36: std_unique_ptr_Discounted__std_default_delete_Discounted__ = ZeroInitialization::zero_init());
            std_unique_ptr_Item__std_default_delete_Item__::constructor_7_2(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_36,
                    make_unique_77(&raw mut __tmp_36, LvalueRef::bind(&(*this)),)
                )),
            )
        };
        return;
    }
    pub unsafe fn describe(this: LvalueRef<Const<Self>>, os: LvalueRef<Stream>) {
        let this = this.as_ptr() as *const Discounted;
        let os = os.as_ptr() as *mut Stream;
        Item::describe(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(os),
        );
        {
            {
                {
                    (*os).put_c_str((c" (-".as_ptr()) as *const libc::c_char);
                };
                {
                    (*os).put((*this).pct_);
                }
            };
            {
                (*os).put_c_str((c"%)".as_ptr()) as *const libc::c_char);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Discounted>>) {
        let _a0 = _a0.as_ptr() as *const Discounted;
        Item::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Discounted::__VTABLE_0));
        (&raw mut (*this).pct_).write((*_a0).pct_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Discounted>) {
        let _a0 = _a0.as_ptr() as *mut Discounted;
        Item::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Discounted::__VTABLE_0));
        (&raw mut (*this).pct_).write((*_a0).pct_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct Bundle {
    pub __base: Item,
    parts_: CxxVector<std_unique_ptr_Item__std_default_delete_Item__>,
}
impl Bundle {
    const __VTABLE_0: Item_VTable =
        Item_VTable {
            __type: TypeInfo::of::<Bundle>(c"6Bundle"),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(__this, Bundle, __base) as *mut Bundle;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Bundle>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(__this, Bundle, __base) as *mut Bundle;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(__this, Bundle, __base) as *mut Bundle;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            price: |__this| unsafe {
                Bundle::price(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const Item,
                    Bundle,
                    __base
                ) as *const Bundle))
            },
            clone: |__this, __a0| unsafe {
                Bundle::clone(
                    LvalueRef::bind(derived_ptr!(__this.as_ptr() as *const Item, Bundle, __base)
                        as *const Bundle),
                    __a0,
                )
            },
            describe: |__this, __a0| unsafe {
                Bundle::describe(
                    LvalueRef::bind(derived_ptr!(__this.as_ptr() as *const Item, Bundle, __base)
                        as *const Bundle),
                    __a0,
                )
            },
        };
    pub unsafe fn price_virtual(this: LvalueRef<Const<Bundle>>) -> Money {
        Item::price_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Bundle, __base) as *const Item,
        ))
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<Bundle>>,
        __a0: *mut std_unique_ptr_Item__std_default_delete_Item__,
    ) {
        Item::clone_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Bundle, __base) as *const Item),
            __a0,
        )
    }
    pub unsafe fn describe_virtual(this: LvalueRef<Const<Bundle>>, __a0: LvalueRef<Stream>) {
        Item::describe_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *const Bundle, __base) as *const Item),
            __a0,
        )
    }
}
impl Bundle {
    unsafe fn delete_virtual(__p: *mut Bundle) {
        let __p = base_ptr!(__p, __base) as *mut Item;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Bundle {
    unsafe fn destroy_virtual(this: LvalueRef<Bundle>) {
        let __p = this.as_ptr() as *mut Bundle;
        let __p = base_ptr!(__p, __base) as *mut Item;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Bundle {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        {
            temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Item::constructor_1(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(__tmp_37 = std::mem::replace(&mut (*n), vec![0]))),
                <Money>::default(),
            )
        };
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bundle::__VTABLE_0));
        Constructor::construct(&raw mut (*this).parts_, ());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Bundle>>) {
        let o = o.as_ptr() as *const Bundle;
        Item::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*o).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bundle::__VTABLE_0));
        Constructor::construct(&raw mut (*this).parts_, ());
        {
            let mut __begin1: RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> =
                ((*o).parts_).begin();
            let mut __end1: RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> =
                ((*o).parts_).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let p: *const std_unique_ptr_Item__std_default_delete_Item__ =
                    &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                        as *const std_unique_ptr_Item__std_default_delete_Item__));
                {
                    temporary!(__tmp_38: std_unique_ptr_Item__std_default_delete_Item__ = ZeroInitialization::zero_init());
                    CxxVector::push_back((& mut ( * this ) . parts_ ).bind_lvalue(), (temporary!(__tmp_38, Item::clone_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Item__std_default_delete_Item__ :: operator_arrow ( LvalueRef::bind(&raw const ( * p ) ) , ) ) .cast_const() ) ) , &raw mut __tmp_38 , ) )).bind_rvalue())
                };
            }
        }
    }
    pub unsafe fn add(this: LvalueRef<Self>, i: LvalueRef<Const<Item>>) -> LvalueRef<Bundle> {
        let this = this.as_ptr() as *mut Bundle;
        let i = i.as_ptr() as *const Item;
        {
            temporary!(__tmp_39: std_unique_ptr_Item__std_default_delete_Item__ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).parts_).bind_lvalue(),
                (temporary!(
                    __tmp_39,
                    Item::clone_virtual(LvalueRef::bind(&raw const (*i)), &raw mut __tmp_39,)
                ))
                .bind_rvalue(),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn price(this: LvalueRef<Const<Self>>) -> Money {
        let this = this.as_ptr() as *const Bundle;
        {
            temporary!(__tmp_40: RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> = ZeroInitialization::zero_init());
            temporary!(__tmp_41: RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> = ZeroInitialization::zero_init());
            return {
                temporary!(__tmp_40 = ((*this).parts_).begin());
                temporary!(__tmp_41 = ((*this).parts_).end());
                accumulate_93(
                    ParameterObject::bind(&mut __tmp_40),
                    ParameterObject::bind(&mut __tmp_41),
                    <Money>::default(),
                    lambda!(Generic, {}, |mut m: Money,
                                          p: LvalueRef<
                        Const<std_unique_ptr_Item__std_default_delete_Item__>,
                    >|
                     -> Money {
                        let p = p.as_ptr() as *const std_unique_ptr_Item__std_default_delete_Item__;
                        return {
                            let _a: Money = m;
                            operator_add_84 ( _a , Item::price_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Item__std_default_delete_Item__ :: operator_arrow ( LvalueRef::bind(&raw const ( * p ) ) , ) ) .cast_const() ) ) , ) , )
                        };
                    }),
                )
            };
        };
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_unique_ptr_Item__std_default_delete_Item__,
    ) {
        let this = this.as_ptr() as *const Bundle;
        {
            temporary!(__tmp_42: std_unique_ptr_Bundle__std_default_delete_Bundle__ = ZeroInitialization::zero_init());
            std_unique_ptr_Item__std_default_delete_Item__::constructor_7_3(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_42,
                    make_unique_78(&raw mut __tmp_42, LvalueRef::bind(&(*this)),)
                )),
            )
        };
        return;
    }
    pub unsafe fn describe(this: LvalueRef<Const<Self>>, os: LvalueRef<Stream>) {
        let this = this.as_ptr() as *const Bundle;
        let os = os.as_ptr() as *mut Stream;
        Item::describe(
            LvalueRef::bind(&raw const (*this).__base),
            LvalueRef::bind(os),
        );
        {
            (*os).put_c_str((c" [".as_ptr()) as *const libc::c_char);
        };
        let mut first: bool = true;
        {
            let mut __begin1: RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> =
                ((*this).parts_).begin();
            let mut __end1: RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__> =
                ((*this).parts_).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let p: *const std_unique_ptr_Item__std_default_delete_Item__ =
                    &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                        as *const std_unique_ptr_Item__std_default_delete_Item__));
                if {
                    temporary!(__tmp_43: bool = ZeroInitialization::zero_init());
                    !({
                        temporary!(__tmp_43 = false);
                        exchange_94(LvalueRef::bind(&mut first), RvalueRef::bind(&mut __tmp_43))
                    })
                } {
                    {
                        (*os).put_c_str((c", ".as_ptr()) as *const libc::c_char);
                    };
                }
                {
                    (  * os   ).put_str(&string_bytes( &( * ((Item::name ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Item__std_default_delete_Item__ :: operator_arrow ( LvalueRef::bind(&raw const ( * p ) ) , ) ) .cast_const() ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ));
                };
            }
        }
        {
            (*os).put(']' as libc::c_char);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct TopN_std_pair_int__std_basic_string_char____std_greater_void__ { q_ : std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__ , n_ : usize , }
impl TopN_std_pair_int__std_basic_string_char____std_greater_void__ {
    pub unsafe fn constructor_1(this: *mut Self, mut n: usize) {
        std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::constructor_1(&raw mut (*this).q_) ;
        (&raw mut (*this).n_).write(n);
    }
    pub unsafe fn push(this: LvalueRef<Self>, t: ParameterObject<(i32, Vec<libc::c_char>)>) {
        let t = t.as_ptr() as *mut (i32, Vec<libc::c_char>);
        let this =
            this.as_ptr() as *mut TopN_std_pair_int__std_basic_string_char____std_greater_void__;
        std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::push_18 ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , RvalueRef ::bind ( t ) , ) ;
        if   ( std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::size ( LvalueRef::bind(&raw const ( * this ) . q_ ) , ) ) > ( ( * this ) . n_ )   { std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::pop ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , ) ;
}
    }
    pub unsafe fn drain(this: LvalueRef<Self>, __return: *mut CxxVector<(i32, Vec<libc::c_char>)>) {
        let this =
            this.as_ptr() as *mut TopN_std_pair_int__std_basic_string_char____std_greater_void__;
        object!(v, CxxVector<(i32, Vec<libc::c_char>)>, |v| {
            Constructor::construct(v, ())
        });
        'loop_: while ! ( std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::empty ( LvalueRef::bind(&raw const ( * this ) . q_ ) , ) ) { CxxVector::push_back((& mut v ).bind_lvalue(), ( (std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::top ( LvalueRef::bind(&raw const ( * this ) . q_ ) , ) ).as_ptr() as *const (i32, Vec<libc::c_char>)   ).bind_lvalue_const()) ;
std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::pop ( LvalueRef::bind(&raw mut ( * this ) . q_ ) , ) ;
}
        {
            temporary!(__tmp_44: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            temporary!(__tmp_45: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_44 = (v).begin());
                temporary!(__tmp_45 = (v).end());
                reverse_95(
                    ParameterObject::bind(&mut __tmp_44),
                    ParameterObject::bind(&mut __tmp_45),
                )
            }
        };
        Constructor::construct(__return, ((&mut v).bind_rvalue(),));
        return;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<TopN_std_pair_int__std_basic_string_char____std_greater_void__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut TopN_std_pair_int__std_basic_string_char____std_greater_void__;
        std_priority_queue_std_pair_int__std_basic_string_char____std_vector_std_pair_int__std_basic_string_char____std_allocator_std_pair_int__std_basic_string_char______std_greater_void__::constructor_16(&raw mut (*this).q_, RvalueRef::bind(& mut ( * _a0 ) . q_ )) ;
        (&raw mut (*this).n_).write((*_a0).n_);
    }
}
pub unsafe fn split_96(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
    mut d: libc::c_char,
) {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
        v,
        ()
    ));
    let mut is: Stream = Stream::from_bytes(string_bytes(&(*s)), (Stream::IN) | Stream::IN);
    let _dtor_is = DestroyGuard::new(&raw mut is);
    {
        let mut t: Vec<libc::c_char> = vec![0];
        let _dtor_t = DestroyGuard::new(&raw mut t);
        'loop_: while !(*{
            (is).get_line(&mut t, (d) as u8);
            &mut (is)
        })
        .is_failed()
        {
            CxxVector::push_back((&mut v).bind_lvalue(), (&mut t).bind_lvalue_const());
        }
    }
    Constructor::construct(__return, ((&mut v).bind_rvalue(),));
    return;
}
pub unsafe fn trim_97(__return: *mut Vec<libc::c_char>, s: ParameterObject<Vec<libc::c_char>>) {
    let s = s.as_ptr() as *mut Vec<libc::c_char>;
    let mut sp: FnPtr<fn(u8) -> i32> = FnPtr::<fn(u8) -> i32>::new(|mut c: u8| -> i32 {
        unsafe {
            return libcc2rs::ctype::isspace(c as i32);
        }
    });
    {
        temporary!(__tmp_47: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            {
                let _self_: *mut Vec<libc::c_char> = s;
                temporary!(
                    __tmp_46,
                    Constructor::construct(
                        &raw mut __tmp_46,
                        (
                            (temporary!(__tmp_47 = RandomAccessIterator::Vec((*s).as_mut_ptr())))
                                .bind_lvalue_const(),
                        )
                    )
                );
                temporary!(
                    __tmp_48,
                    Constructor::construct(
                        &raw mut __tmp_48,
                        ((temporary!(__tmp_49, {
                            temporary!(__tmp_50 = RandomAccessIterator::Vec((*s).as_mut_ptr()));
                            temporary!(
                                __tmp_51 = RandomAccessIterator::Vec(
                                    (*s).as_mut_ptr().add((*s).len() - 1)
                                )
                            );
                            find_if_not_98(
                                &raw mut __tmp_49,
                                ParameterObject::bind(&mut __tmp_50),
                                ParameterObject::bind(&mut __tmp_51),
                                sp.copy_from(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_erase_99(
                    &raw mut __v,
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_46),
                    ParameterObject::bind(&mut __tmp_48),
                )
            };
        }
    };
    {
        temporary!(__tmp_54: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ = ZeroInitialization::zero_init());
        temporary!(__tmp_53: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            {
                let _self_: *mut Vec<libc::c_char> = s;
                temporary!(__tmp_52, Constructor::construct( &raw mut __tmp_52 , ((temporary!(__tmp_53, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(& ( * (temporary!(__tmp_54 =   { let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_100 ( LvalueRef ::bind ( s ) , ) ; let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_101 ( LvalueRef ::bind ( s ) , ) ; find_if_not_102 ( _first , _last , sp .copy_from() , ) }   ) ) ) ) , &raw mut __tmp_53 , ) )).bind_lvalue_const(),)) );
                temporary!(
                    __tmp_55,
                    Constructor::construct(
                        &raw mut __tmp_55,
                        ((temporary!(
                            __tmp_56 =
                                RandomAccessIterator::Vec((*s).as_mut_ptr().add((*s).len() - 1))
                        ))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_erase_99(
                    &raw mut __v,
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_52),
                    ParameterObject::bind(&mut __tmp_55),
                )
            };
        }
    };
    __return.write(std::mem::replace(&mut (*s), vec![0]));
    return;
}
pub unsafe fn balanced_103(s: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    object!(
        st,
        std_stack_char__std_deque_char__std_allocator_char___::constructor_1()
    );
    std::cell::LazyCell::force(&*&raw const m_104);
    {
        let mut __begin1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*s).as_ptr().cast_mut());
        let mut __end1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*s).as_ptr().add((*s).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char);
            if {
                temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ((*temporary!(
                    __tmp_62 = std::slice::from_raw_parts(
                        c"([{".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"([{".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))
                .find_chars(&[c], 0_usize))
                    != (usize::MAX)
            } {
                std_stack_char__std_deque_char__std_allocator_char___::push_13(
                    LvalueRef::bind(&raw mut st),
                    LvalueRef::bind(&c),
                );
            } else {
                let mut it : std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::find_61 ( LvalueRef::bind(&raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut m_104)) . __base ) , LvalueRef ::bind ( & c ) , ) ;
                if {
                    temporary!(__tmp_63: std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_hash_iterator_std_pair_const_char__char___true_  = & it ;
                        temporary!(__tmp_63 = std___cpp2rust_hash_table_char__std_pair_const_char__char___std___cpp2rust_key_of_map_char__char___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char____true_::end_25 ( LvalueRef::bind(&raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut m_104)) . __base ) , ) );
                        operator_ne_63(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_63))
                    }
                } {
                    if ( std_stack_char__std_deque_char__std_allocator_char___::empty ( LvalueRef::bind(&raw const st ) , ) ) || (   (   ( * ((std_stack_char__std_deque_char__std_allocator_char___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut libc::c_char ) ) as i32   ) != (   ( (  * std___cpp2rust_hash_iterator_std_pair_const_char__char___true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) as i32   )   ) { return false ;
}
                    std_stack_char__std_deque_char__std_allocator_char___::pop(LvalueRef::bind(
                        &raw mut st,
                    ));
                }
            }
        }
    }
    return std_stack_char__std_deque_char__std_allocator_char___::empty(LvalueRef::bind(
        &raw const st,
    ));
}
static mut m_104 : std::cell::LazyCell < Box<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ > > = std::cell::LazyCell ::new(|| unsafe { { let __static: Box<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ > = { let mut __v: Box<std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___ > = Box::new(ZeroInitialization::zero_init()); { temporary!(__tmp_58: [ (libc::c_char, libc::c_char) ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_57: CxxInitializerList<(libc::c_char, libc::c_char)> = ZeroInitialization::zero_init());temporary!(__tmp_59: std_hash_char_ = ZeroInitialization::zero_init());temporary!(__tmp_60: std_equal_to_char_ = ZeroInitialization::zero_init());temporary!(__tmp_61: CxxAllocator<(libc::c_char, libc::c_char)> = ZeroInitialization::zero_init());std_unordered_map_char__char__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__char___::constructor_13(&raw mut *__v, ParameterObject::bind(temporary!(__tmp_57 = CxxInitializerList::new(  temporary!(__tmp_58 = [ (   ')' as libc::c_char    ,    '(' as libc::c_char    ) , (   ']' as libc::c_char    ,    '[' as libc::c_char    ) , (   '}' as libc::c_char    ,    '{' as libc::c_char    ) , ] )  as *const (libc::c_char, libc::c_char)   , 3) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_59 = <std_hash_char_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_60 = <std_equal_to_char_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_61 = CxxAllocator::zero_init() ) )) } ;
__v } ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(&mut **std::cell::LazyCell::force_mut(&mut *&raw mut m_104)))); __static } } ) ;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(shop, CxxVector<std_shared_ptr_Item_>, |shop| {
        Constructor::construct(shop, ())
    });
    {
        temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: Money = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std_shared_ptr_Item_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut shop).bind_lvalue(),
            (temporary!(__tmp_64, {
                temporary!(
                    __tmp_65 = {
                        temporary!(
                            __tmp_66 = std::slice::from_raw_parts(
                                c"1.5".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"1.5".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        );
                        Money::parse(LvalueRef::bind(&mut __tmp_66))
                    }
                );
                make_shared_79(
                    &raw mut __tmp_64,
                    &std::mem::transmute(*b"pen\0"),
                    RvalueRef::bind(&mut __tmp_65),
                )
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_69: Money = ZeroInitialization::zero_init());
        temporary!(__tmp_70: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_68: std_shared_ptr_Discounted_ = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_shared_ptr_Item_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut shop).bind_lvalue(),
            (temporary!(
                __tmp_67,
                std_shared_ptr_Item_::constructor_12_2(
                    &raw mut __tmp_67,
                    RvalueRef::bind(temporary!(__tmp_68, {
                        temporary!(__tmp_69 = operator_literal__usd_90(20_u64,));
                        temporary!(__tmp_70 = 15);
                        make_shared_80(
                            &raw mut __tmp_68,
                            &std::mem::transmute(*b"book\0"),
                            RvalueRef::bind(&mut __tmp_69),
                            RvalueRef::bind(&mut __tmp_70),
                        )
                    }))
                )
            ))
            .bind_rvalue(),
        )
    };
    object!(b, Bundle, |b| {
        temporary!(__tmp_71: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Bundle::constructor_1(
            b,
            ParameterObject::bind(temporary!(
                __tmp_71 = std::slice::from_raw_parts(
                    c"kit".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"kit".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
        )
    });
    {
        temporary!(__tmp_73: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: Item = ZeroInitialization::zero_init());
        {
            let __object = &raw mut (*(({
                let __object = &raw mut (*((Bundle::add(
                    LvalueRef::bind(&raw mut b),
                    LvalueRef::bind(
                        &(*((std_shared_ptr_Item_::operator_deref(LvalueRef::bind(
                            &raw const (*(shop).element(0_usize)),
                        )))
                        .as_ptr() as *mut Item)),
                    ),
                ))
                .as_ptr() as *mut Bundle));
                let _i: *const Item = &(*((std_shared_ptr_Item_::operator_deref(LvalueRef::bind(
                    &raw const (*(shop).element(1_usize)),
                )))
                .as_ptr() as *mut Item));
                Bundle::add(LvalueRef::bind(__object), LvalueRef::bind(_i))
            })
            .as_ptr() as *mut Bundle));
            temporary!(
                __tmp_72,
                Item::constructor_1(
                    &raw mut __tmp_72,
                    ParameterObject::bind(temporary!(
                        __tmp_73 = std::slice::from_raw_parts(
                            c"cup".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"cup".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    )),
                    {
                        let mut __v: Money = ZeroInitialization::zero_init();
                        Money::constructor_2(&raw mut __v, 799_i64);
                        __v
                    }
                )
            );
            Bundle::add(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_72))
        }
    };
    {
        temporary!(__tmp_75: std_shared_ptr_Bundle_ = ZeroInitialization::zero_init());
        temporary!(__tmp_74: std_shared_ptr_Item_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut shop).bind_lvalue(),
            (temporary!(
                __tmp_74,
                std_shared_ptr_Item_::constructor_12_3(
                    &raw mut __tmp_74,
                    RvalueRef::bind(temporary!(
                        __tmp_75,
                        make_shared_81(&raw mut __tmp_75, LvalueRef::bind(&mut b),)
                    ))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<std_shared_ptr_Item_> = (shop).begin();
        let mut __end1: RandomAccessIterator<std_shared_ptr_Item_> = (shop).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *mut std_shared_ptr_Item_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_shared_ptr_Item_));
            match ((({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_92(
                    LvalueRef::bind(_os),
                    LvalueRef::bind(
                        &(*((std_shared_ptr_Item_::operator_deref(LvalueRef::bind(&raw const (*i))))
                            .as_ptr() as *mut Item)),
                    ),
                )
            })
            .as_ptr() as *mut Stream) as *mut Stream,)
            {
                (__tmp_76,) => {
                    (*__tmp_76).put('\n' as libc::c_char);
                }
            };
        }
    }
    {
        temporary!(__tmp_77: RandomAccessIterator<std_shared_ptr_Item_> = ZeroInitialization::zero_init());
        temporary!(__tmp_78: RandomAccessIterator<std_shared_ptr_Item_> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_77 = (shop).begin());
            temporary!(__tmp_78 = (shop).end());
            sort_105(
                ParameterObject::bind(&mut __tmp_77),
                ParameterObject::bind(&mut __tmp_78),
                lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<std_shared_ptr_Item_>,
                     b: LvalueRef<std_shared_ptr_Item_>|
                     -> bool {
                        let a = a.as_ptr() as *mut std_shared_ptr_Item_;
                        let b = b.as_ptr() as *mut std_shared_ptr_Item_;
                        return {
                            let _a: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*b)),
                                ))
                                .cast_const()),
                            ));
                            let _b: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*a)),
                                ))
                                .cast_const()),
                            ));
                            operator_lt_86(_a, _b)
                        };
                    },
                    |a: LvalueRef<std_shared_ptr_Item_>,
                     b: LvalueRef<Const<std_shared_ptr_Item_>>|
                     -> bool {
                        let a = a.as_ptr() as *mut std_shared_ptr_Item_;
                        let b = b.as_ptr() as *const std_shared_ptr_Item_;
                        return {
                            let _a: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*b)),
                                ))
                                .cast_const()),
                            ));
                            let _b: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*a)),
                                ))
                                .cast_const()),
                            ));
                            operator_lt_86(_a, _b)
                        };
                    },
                    |a: LvalueRef<Const<std_shared_ptr_Item_>>,
                     b: LvalueRef<std_shared_ptr_Item_>|
                     -> bool {
                        let a = a.as_ptr() as *const std_shared_ptr_Item_;
                        let b = b.as_ptr() as *mut std_shared_ptr_Item_;
                        return {
                            let _a: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*b)),
                                ))
                                .cast_const()),
                            ));
                            let _b: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*a)),
                                ))
                                .cast_const()),
                            ));
                            operator_lt_86(_a, _b)
                        };
                    },
                    |a: LvalueRef<Const<std_shared_ptr_Item_>>,
                     b: LvalueRef<Const<std_shared_ptr_Item_>>|
                     -> bool {
                        let a = a.as_ptr() as *const std_shared_ptr_Item_;
                        let b = b.as_ptr() as *const std_shared_ptr_Item_;
                        return {
                            let _a: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*b)),
                                ))
                                .cast_const()),
                            ));
                            let _b: Money = Item::price_virtual(LvalueRef::bind(
                                &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                    LvalueRef::bind(&raw const (*a)),
                                ))
                                .cast_const()),
                            ));
                            operator_lt_86(_a, _b)
                        };
                    }
                ),
            )
        }
    };
    {
        temporary!(__tmp_81: Money = ZeroInitialization::zero_init());
        {
            {
                match (match ({
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                &(*((Item::name(LvalueRef::bind(
                                    &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                        LvalueRef::bind(&raw const (*(shop).front())),
                                    ))
                                    .cast_const()),
                                )))
                                .as_ptr()
                                    as *const Vec<libc::c_char>)),
                            ));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).with_flags(Stream::FIXED, Stream::FLOATFIELD);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_80,) => {
                        (*__tmp_80).put(SetPrecision(1));
                        &raw mut (*__tmp_80)
                    }
                } as *mut Stream,)
                {
                    (__tmp_79,) => {
                        (*__tmp_79).put(Money::to_f64(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_81 = Item::price_virtual(LvalueRef::bind(
                                    &raw const (*(std_shared_ptr_Item_::operator_arrow(
                                        LvalueRef::bind(&raw const (*(shop).back())),
                                    ))
                                    .cast_const())
                                ),)
                            ))),
                        )));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).with_flags(0, Stream::FLOATFIELD);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(
        top,
        TopN_std_pair_int__std_basic_string_char____std_greater_void__::constructor_1(3_usize)
    );
    object!(freq, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_1());
    {
        temporary!(__tmp_82: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        let __range1: *mut CxxVector<Vec<libc::c_char>> = {
            temporary!(__tmp_83: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_82, {
                temporary!(
                    __tmp_83 = std::slice::from_raw_parts(
                        c"the cat and the dog and the bird".as_ptr(),
                        (0..)
                            .take_while(
                                |&i| *(c"the cat and the dog and the bird".as_ptr()).add(i) != 0
                            )
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                split_96(
                    &raw mut __tmp_82,
                    LvalueRef::bind(&mut __tmp_83),
                    ' ' as libc::c_char,
                )
            })
        };
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (*__range1).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let w: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            ( * ((std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut freq ) , LvalueRef ::bind ( w ) , ) ).as_ptr() as *mut i32 ) ) .prefix_inc() ;
        }
    }
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut freq . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut freq . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & __begin1 ;
            operator_ne_73(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let __decomp_106 : *mut (Vec<libc::c_char>, i32) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ;
                let w: *const Vec<libc::c_char> = &mut *(*__decomp_106).get_mut::<0>();
                let n: *mut i32 = &mut *(*__decomp_106).get_mut::<1>();
                {
                    temporary!(__tmp_84: (i32, Vec<libc::c_char>) = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_84 = (*n, (*w).clone()));
                        TopN_std_pair_int__std_basic_string_char____std_greater_void__::push(
                            LvalueRef::bind(&raw mut top),
                            ParameterObject::bind(&mut __tmp_84),
                        )
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_85: CxxVector<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        let __range1: *mut CxxVector<(i32, Vec<libc::c_char>)> = temporary!(
            __tmp_85,
            TopN_std_pair_int__std_basic_string_char____std_greater_void__::drain(
                LvalueRef::bind(&raw mut top),
                &raw mut __tmp_85,
            )
        );
        let mut __begin1: RandomAccessIterator<(i32, Vec<libc::c_char>)> = (*__range1).begin();
        let mut __end1: RandomAccessIterator<(i32, Vec<libc::c_char>)> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_107: *mut (i32, Vec<libc::c_char>) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, Vec<libc::c_char>)));
            let n: *mut i32 = &mut *(*__decomp_107).get_mut::<0>();
            let w: *mut Vec<libc::c_char> = &mut *(*__decomp_107).get_mut::<1>();
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*w)));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(*n);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    {
        temporary!(__tmp_90: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_89: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_92: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (match ({
                match ({
                    (*libcc2rs::cout_unsafe()).put('[' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream,)
                {
                    (__tmp_88,) => {
                        (*__tmp_88).put_str(&string_bytes(
                            &(*temporary!(__tmp_89, {
                                temporary!(
                                    __tmp_90 = std::slice::from_raw_parts(
                                        c"  padded text \t".as_ptr(),
                                        (0..)
                                            .take_while(
                                                |&i| *(c"  padded text \t".as_ptr()).add(i) != 0
                                            )
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                );
                                trim_97(&raw mut __tmp_89, ParameterObject::bind(&mut __tmp_90))
                            })),
                        ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(']' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_87,) => {
                    (*__tmp_87).put({
                        temporary!(
                            __tmp_91 = std::slice::from_raw_parts(
                                c"{[()]}".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"{[()]}".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        );
                        balanced_103(LvalueRef::bind(&mut __tmp_91))
                    });
                    &raw mut (*__tmp_87)
                }
            } as *mut Stream,)
            {
                (__tmp_86,) => {
                    (*__tmp_86).put({
                        temporary!(
                            __tmp_92 = std::slice::from_raw_parts(
                                c"([)]".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"([)]".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        );
                        balanced_103(LvalueRef::bind(&mut __tmp_92))
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(byLen, std_multimap_int__std_basic_string_char___std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut freq . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut freq . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & __begin1 ;
            operator_ne_73(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let __decomp_108 : *mut (Vec<libc::c_char>, i32) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ;
                let w: *const Vec<libc::c_char> = &mut *(*__decomp_108).get_mut::<0>();
                let n: *mut i32 = &mut *(*__decomp_108).get_mut::<1>();
                {
                    temporary!(__tmp_93: u64 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_93 = ((*w).len() - 1) as u64);
                        let _args_1: *const Vec<libc::c_char> = &(*w);
                        std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::emplace_45_unsigned_long_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw mut byLen . __base ) , RvalueRef ::bind ( & mut __tmp_93 ) , LvalueRef ::bind ( _args_1 ) , )
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    object!(joined, Vec<libc::c_char>, |joined| {
        temporary!(__tmp_95: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_94: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = next_109 ( std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(&raw mut byLen . __base ) , ) , 1_isize , ) ;
            let _last: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(&raw mut byLen . __base ) , ) ;
            temporary!(__tmp_94 = ((  * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_95 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_greater_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(&raw mut byLen . __base ) , ) ) ) ) ) , )   ).1 ).clone() );
            accumulate_110(
                joined,
                _first,
                _last,
                ParameterObject::bind(&mut __tmp_94),
                lambda!(
                    Generic,
                    {},
                    |__return: *mut Vec<libc::c_char>,
                     a: ParameterObject<Vec<libc::c_char>>,
                     p: LvalueRef<(i32, Vec<libc::c_char>)>| {
                        let a = a.as_ptr() as *mut Vec<libc::c_char>;
                        let p = p.as_ptr() as *mut (i32, Vec<libc::c_char>);
                        __return.write({
                            let mut __s = {
                                let mut __tmp2 = std::mem::replace(&mut (*a), vec![0]);
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c"-".as_ptr(),
                                    (0..).position(|i| *(c"-".as_ptr()).add(i) == 0).unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(((*p).1).chars());
                            __s
                        });
                        return;
                    }
                ),
            )
        }
    });
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&joined));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(a, std_set_int__std_less_int___std_allocator_int__, |a| {
        temporary!(__tmp_97: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_96: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            a,
            ParameterObject::bind(temporary!(
                __tmp_96 =
                    CxxInitializerList::new(temporary!(__tmp_97 = [1, 2, 3, 4,]) as *const i32, 4)
            )),
        )
    });
    object!(c, std_set_int__std_less_int___std_allocator_int__, |c| {
        temporary!(__tmp_99: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_98: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            c,
            ParameterObject::bind(temporary!(
                __tmp_98 =
                    CxxInitializerList::new(temporary!(__tmp_99 = [3, 4, 5,]) as *const i32, 3)
            )),
        )
    });
    object!(out, CxxVector<i32>, |out| Constructor::construct(out, ()));
    {
        let _first1: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut a . __base ) , ) ;
        let _last1: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut a . __base ) , ) ;
        let _first2: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut c . __base ) , ) ;
        let _last2: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut c . __base ) , ) ;
        set_symmetric_difference_111(
            _first1,
            _last1,
            _first2,
            _last2,
            back_inserter_0(LvalueRef::bind(&mut out)),
        )
    };
    object!(dq, std_deque_int__std_allocator_int__, |dq| {
        temporary!(__tmp_100: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_deque_int__std_allocator_int__::constructor_5_1(
            dq,
            vector_rbegin_112(LvalueRef::bind(&mut out)),
            vector_rend_113(LvalueRef::bind(&mut out)),
            LvalueRef::bind(temporary!(__tmp_100 = CxxAllocator::zero_init())),
        )
    });
    {
        temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_101 = 0);
            std_deque_int__std_allocator_int__::push_front_49(
                LvalueRef::bind(&raw mut dq),
                RvalueRef::bind(&mut __tmp_101),
            )
        }
    };
    {
        let _first: std___cpp2rust_deque_iterator_int__false_ =
            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut dq));
        let _last: std___cpp2rust_deque_iterator_int__false_ =
            std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut dq));
        copy_114(_first, _last, {
            let mut __v: std_ostream_iterator_int__char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                &raw mut __v,
                LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                c" ".as_ptr(),
            );
            __v
        })
    };
    object!(
        __decomp_115,
        (
            std___cpp2rust_deque_iterator_int__false_,
            std___cpp2rust_deque_iterator_int__false_
        ),
        |__decomp_115| ({
            let _first: std___cpp2rust_deque_iterator_int__false_ =
                std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut dq));
            let _last: std___cpp2rust_deque_iterator_int__false_ =
                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut dq));
            minmax_element_116(__decomp_115, _first, _last)
        })
    );
    let lo: *mut std___cpp2rust_deque_iterator_int__false_ = &mut *(__decomp_115).get_mut::<0>();
    let hi: *mut std___cpp2rust_deque_iterator_int__false_ = &mut *(__decomp_115).get_mut::<1>();
    {
        match ({
            let mut __tmp_103 = {
                *((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const (*lo),
                )))
                .as_ptr() as *mut i32)
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_103);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_102,) => {
                (*__tmp_102).put(
                    *((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        &raw const (*hi),
                    )))
                    .as_ptr() as *mut i32),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_106: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_107: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            {
                {
                    {
                        {
                            match (match ({
                                (*libcc2rs::cout_unsafe())
                                    .with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA);
                                &raw mut (*libcc2rs::cout_unsafe())
                            } as *mut Stream,)
                            {
                                (__tmp_105,) => {
                                    (*__tmp_105).put({
                                        temporary!(__tmp_106 = (out).begin());
                                        temporary!(__tmp_107 = (out).end());
                                        is_sorted_117(
                                            ParameterObject::bind(&mut __tmp_106),
                                            ParameterObject::bind(&mut __tmp_107),
                                        )
                                    });
                                    &raw mut (*__tmp_105)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_104,) => {
                                    (*__tmp_104).put(SetWidth(8));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe())
                                    .with_flags(Stream::HEX, Stream::BASEFIELD);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe())
                                .with_flags(Stream::SHOWBASE, Stream::SHOWBASE);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(255);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).with_flags(Stream::DEC, Stream::BASEFIELD);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn advance_by_118(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = it.as_ptr()
        as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * it ) ) , ) ;
        }
        n.prefix_dec();
    }
    'loop_: while (n) < (0_i64) {
        'for_body: {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut ( * it ) ) , ) ;
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_119(
    it: LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    mut n: i64,
) {
    let it = it.as_ptr()
        as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_;
    advance_by_118(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn next_109(
    mut it: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    mut n: isize,
) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    advance_119(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn find_if_not_98(
    __return: *mut RandomAccessIterator<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut pred: FnPtr<fn(u8) -> i32>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (pred.call(
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut libc::c_char))
            as u8,
    ) != 0)
    {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_if_not_102(
    mut first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    mut last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    mut pred: FnPtr<fn(u8) -> i32>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    'loop_: while (   { let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = & first ; operator_ne_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   ) && (   pred .call (   ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char ) ) as u8   , ) != 0   ) { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
}
    return first.clone();
}
pub unsafe fn copy_114(
    mut first: std___cpp2rust_deque_iterator_int__false_,
    mut last: std___cpp2rust_deque_iterator_int__false_,
    mut out: std_ostream_iterator_int__char__std_char_traits_char__,
) -> std_ostream_iterator_int__char__std_char_traits_char__ {
    'loop_: while {
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
        operator_ne_57(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let _value: *const i32 =
                    &(*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const first),
                    ))
                    .as_ptr() as *mut i32));
                std_ostream_iterator_int__char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostream_iterator_int__char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( _value ) , )
            };
            std_ostream_iterator_int__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(&raw mut first));
    }
    return out;
}
pub unsafe fn iter_swap_120(
    a: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    b: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr()
            as *mut (i32, Vec<libc::c_char>))
            .bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr()
            as *mut (i32, Vec<libc::c_char>))
            .bind_lvalue(),
    );
}
pub unsafe fn reverse_95(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
        if Cpp17EqualityComparable::is_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_108: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            temporary!(__tmp_109: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_108,
                    Constructor::construct(&raw mut __tmp_108, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_109,
                    Constructor::construct(&raw mut __tmp_109, ((last).bind_lvalue_const(),))
                );
                iter_swap_120(
                    ParameterObject::bind(&mut __tmp_108),
                    ParameterObject::bind(&mut __tmp_109),
                )
            }
        };
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn is_sorted_until_121(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            {
                Constructor::construct(__return, ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_117(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_111: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_112: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_110: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_110, {
                temporary!(
                    __tmp_111,
                    Constructor::construct(&raw mut __tmp_111, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_112,
                    Constructor::construct(&raw mut __tmp_112, ((last).bind_lvalue_const(),))
                );
                is_sorted_until_121(
                    &raw mut __tmp_110,
                    ParameterObject::bind(&mut __tmp_111),
                    ParameterObject::bind(&mut __tmp_112),
                )
            }))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn set_symmetric_difference_111(
    mut first1: std___cpp2rust_tree_iterator_int__true_,
    mut last1: std___cpp2rust_tree_iterator_int__true_,
    mut first2: std___cpp2rust_tree_iterator_int__true_,
    mut last2: std___cpp2rust_tree_iterator_int__true_,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    'loop_: while ({
        let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first1;
        operator_ne_75(LvalueRef::bind(_a), LvalueRef::bind(&last1))
    }) || ({
        let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first2;
        operator_ne_75(LvalueRef::bind(_a), LvalueRef::bind(&last2))
    }) {
        if ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first2;
            operator_eq_72(LvalueRef::bind(_a), LvalueRef::bind(&last2))
        }) || (({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first1;
            operator_ne_75(LvalueRef::bind(_a), LvalueRef::bind(&last1))
        }) && ((*((std___cpp2rust_tree_iterator_int__true_::operator_deref(
            LvalueRef::bind(&raw const first1),
        ))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const first2,
            )))
            .as_ptr() as *const i32))))
        {
            {
                let _value: *const i32 =
                    &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first1,
                    )))
                    .as_ptr() as *const i32));
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first1,
            ));
        } else if ({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first1;
            operator_eq_72(LvalueRef::bind(_a), LvalueRef::bind(&last1))
        }) || ((*((std___cpp2rust_tree_iterator_int__true_::operator_deref(
            LvalueRef::bind(&raw const first2),
        ))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const first1,
            )))
            .as_ptr() as *const i32)))
        {
            {
                let _value: *const i32 =
                    &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first2,
                    )))
                    .as_ptr() as *const i32));
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first2,
            ));
        } else {
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first1,
            ));
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first2,
            ));
        }
    }
    return out;
}
pub unsafe fn heap_rise_122(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<(i32, Vec<libc::c_char>)>,
    mut comp: std_greater_void_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let value = value.as_ptr() as *mut (i32, Vec<libc::c_char>);
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if ! (   std_greater_void_ :: operator_call_1_struct_std_pair_int__class_std_basic_string_char____ref_struct_std_pair_int__class_std_basic_string_char____ref ( LvalueRef::bind(&raw const comp ) , LvalueRef ::bind ( & mut ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(  parent as isize   )).bind_lvalue_const()).as_ptr() ) ) , LvalueRef ::bind ( value ) , )   ) { break ;
}
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, Vec<libc::c_char>),)
        {
            (__tmp_113,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_113).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = parent;
    }
    MoveAssignable::move_assign(
        (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr())
        .bind_lvalue(),
        (value).bind_rvalue(),
    )
    .as_ptr();
}
pub unsafe fn heap_adjust_123(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<(i32, Vec<libc::c_char>)>,
    mut comp: std_greater_void_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let value = value.as_ptr() as *mut (i32, Vec<libc::c_char>);
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _a: *mut (i32, Vec<libc::c_char>) = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *mut (i32, Vec<libc::c_char>) = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_void_ :: operator_call_1_struct_std_pair_int__class_std_basic_string_char____ref_struct_std_pair_int__class_std_basic_string_char____ref ( LvalueRef::bind(&raw const comp ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , )
        } {
            child.prefix_dec();
        }
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, Vec<libc::c_char>),)
        {
            (__tmp_114,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_114).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, Vec<libc::c_char>),)
        {
            (__tmp_115,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_115).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_116: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_116,
                Constructor::construct(&raw mut __tmp_116, ((first).bind_lvalue_const(),))
            );
            heap_rise_122(
                ParameterObject::bind(&mut __tmp_116),
                hole,
                top,
                LvalueRef::bind(value),
                comp,
            )
        }
    };
}
pub unsafe fn push_heap_82(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut comp: std_greater_void_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        object!(value, (i32, Vec<libc::c_char>), |value| {
            Constructor::construct(
                value,
                ((Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_rvalue(),),
            )
        });
        {
            temporary!(__tmp_117: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_117,
                    Constructor::construct(&raw mut __tmp_117, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_122(
                    ParameterObject::bind(&mut __tmp_117),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn pop_heap_83(
    first: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(i32, Vec<libc::c_char>)>>,
    mut comp: std_greater_void_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, Vec<libc::c_char>)>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        object!(value, (i32, Vec<libc::c_char>), |value| {
            Constructor::construct(
                value,
                ((Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_rvalue(),),
            )
        });
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(0_isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, Vec<libc::c_char>),)
        {
            (__tmp_118,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_118).bind_rvalue(),
            )
            .as_ptr(),
        };
        {
            temporary!(__tmp_119: RandomAccessIterator<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_119,
                    Constructor::construct(&raw mut __tmp_119, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_123(
                    ParameterObject::bind(&mut __tmp_119),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn sort_105(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_Item_>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_Item_>;
    {
        temporary!(__tmp_120: RandomAccessIterator<std_shared_ptr_Item_> = ZeroInitialization::zero_init());
        temporary!(__tmp_121: RandomAccessIterator<std_shared_ptr_Item_> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_120,
                Constructor::construct(&raw mut __tmp_120, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_121,
                Constructor::construct(&raw mut __tmp_121, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_124(
                ParameterObject::bind(&mut __tmp_120),
                ParameterObject::bind(&mut __tmp_121),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn stable_sort_generic_124(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_Item_>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_Item_>;
    let last = last.as_ptr() as *mut RandomAccessIterator<std_shared_ptr_Item_>;
    {
        temporary!(__tmp_122: RandomAccessIterator<std_shared_ptr_Item_> = ZeroInitialization::zero_init());
        temporary!(__tmp_123: RandomAccessIterator<std_shared_ptr_Item_> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_122,
                Constructor::construct(&raw mut __tmp_122, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_123,
                Constructor::construct(&raw mut __tmp_123, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<std_shared_ptr_Item_>>,
                 b: LvalueRef<Const<std_shared_ptr_Item_>>|
                 -> bool {
                    let a = a.as_ptr() as *const std_shared_ptr_Item_;
                    let b = b.as_ptr() as *const std_shared_ptr_Item_;
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<std_shared_ptr_Item_>>,
                            LvalueRef<Const<std_shared_ptr_Item_>>,
                        ) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn minmax_element_116(
    __return: *mut (
        std___cpp2rust_deque_iterator_int__false_,
        std___cpp2rust_deque_iterator_int__false_,
    ),
    mut first: std___cpp2rust_deque_iterator_int__false_,
    mut last: std___cpp2rust_deque_iterator_int__false_,
) {
    let mut low: std___cpp2rust_deque_iterator_int__false_ = first;
    let mut high: std___cpp2rust_deque_iterator_int__false_ = first;
    if {
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
        operator_eq_56(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        __return.write((low, high));
        return;
    }
    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(&raw mut first));
    if {
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
        operator_eq_56(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        __return.write((low, high));
        return;
    }
    if (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
        &raw const first,
    )))
    .as_ptr() as *mut i32))
        < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
            &raw const low,
        )))
        .as_ptr() as *mut i32))
    {
        CopyAssignable::copy_assign((&mut low).bind_lvalue(), (&mut first).bind_lvalue_const())
            .as_ptr();
    } else {
        CopyAssignable::copy_assign((&mut high).bind_lvalue(), (&mut first).bind_lvalue_const())
            .as_ptr();
    }
    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(&raw mut first));
    'loop_: while {
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
        operator_ne_57(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            let mut next: std___cpp2rust_deque_iterator_int__false_ = first;
            std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                &raw mut next,
            ));
            if {
                let _a: *const std___cpp2rust_deque_iterator_int__false_ = &next;
                operator_eq_56(LvalueRef::bind(_a), LvalueRef::bind(&last))
            } {
                if (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *mut i32))
                    < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const low),
                    ))
                    .as_ptr() as *mut i32))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut first).bind_lvalue_const(),
                    )
                    .as_ptr();
                } else if !((*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                    LvalueRef::bind(&raw const first),
                ))
                .as_ptr() as *mut i32))
                    < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const high),
                    ))
                    .as_ptr() as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                break 'loop_;
            }
            if (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const next,
            )))
            .as_ptr() as *mut i32))
                < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *mut i32))
            {
                if (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const next,
                )))
                .as_ptr() as *mut i32))
                    < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const low),
                    ))
                    .as_ptr() as *mut i32))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                    LvalueRef::bind(&raw const first),
                ))
                .as_ptr() as *mut i32))
                    < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const high),
                    ))
                    .as_ptr() as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            } else {
                if (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *mut i32))
                    < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const low),
                    ))
                    .as_ptr() as *mut i32))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                    LvalueRef::bind(&raw const next),
                ))
                .as_ptr() as *mut i32))
                    < (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                        LvalueRef::bind(&raw const high),
                    ))
                    .as_ptr() as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            CopyAssignable::copy_assign(
                (&mut first).bind_lvalue(),
                (&mut next).bind_lvalue_const(),
            )
            .as_ptr();
        }
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(&raw mut first));
    }
    __return.write((low, high));
    return;
}
pub unsafe fn accumulate_93(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut init: Money,
    mut op: FnPtr<Generic>,
) -> Money {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_Item__std_default_delete_Item__>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            init =
                op.spec::<fn(
                    Money,
                    LvalueRef<Const<std_unique_ptr_Item__std_default_delete_Item__>>,
                ) -> Money>(0)
                    .call(
                        init,
                        LvalueRef::bind(
                            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *const std_unique_ptr_Item__std_default_delete_Item__)),
                        ),
                    );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn accumulate_110(
    __return: *mut Vec<libc::c_char>,
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: FnPtr<Generic>,
) {
    let init = init.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while {
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = & first ;
        operator_ne_74(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                temporary!(__tmp_125: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        &mut (*(temporary!(__tmp_124, {
                            temporary!(__tmp_125 = std::mem::replace(&mut (*init), vec![0]));
                            op .spec::<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<(i32, Vec<libc::c_char>) >,)>(0) .call ( &raw mut __tmp_124 , ParameterObject::bind(& mut __tmp_125) , LvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , )
                        }))),
                        vec![0],
                    );
                }
            };
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut (*init), vec![0]));
    return;
}
pub unsafe fn exchange_94(object: LvalueRef<bool>, value: RvalueRef<bool>) -> bool {
    let object = object.as_ptr() as *mut bool;
    let value = value.as_ptr() as *mut bool;
    let mut old: bool = *object;
    (*object) = *value;
    return old;
}
pub unsafe fn allocator_allocate_125(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_126(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_unique_ptr_Item__std_default_delete_Item__ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>;
    return <CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_127(
    self_: LvalueRef<CxxAllocator<std_shared_ptr_Item_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_shared_ptr_Item_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_shared_ptr_Item_>;
    return <CxxAllocator<std_shared_ptr_Item_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_128(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_129(
    self_: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, Vec<libc::c_char>) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    return <CxxAllocator<(i32, Vec<libc::c_char>)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_130(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_131(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std_unique_ptr_Item__std_default_delete_Item__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_132(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_Item_>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_shared_ptr_Item_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_shared_ptr_Item_>() as u64) as usize;
}
pub unsafe fn allocator_max_size_133(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_134(
    _a0: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, Vec<libc::c_char>)>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_135(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_136(
    _a0: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut object: *mut (i32, Vec<libc::c_char>),
    args: RvalueRef<(i32, Vec<libc::c_char>)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
    {
        let __p: *mut (i32, Vec<libc::c_char>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_137(
    _a0: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut object: *mut (i32, Vec<libc::c_char>),
    args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
    {
        let __p: *mut (i32, Vec<libc::c_char>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_138(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut object: *mut std_unique_ptr_Item__std_default_delete_Item__,
    args: RvalueRef<std_unique_ptr_Item__std_default_delete_Item__>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>;
    let args = args.as_ptr() as *mut std_unique_ptr_Item__std_default_delete_Item__;
    {
        let __p: *mut std_unique_ptr_Item__std_default_delete_Item__ =
            (object as *mut ::libc::c_void).cast();
        std_unique_ptr_Item__std_default_delete_Item__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_139(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_140(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_Item_>>,
    mut object: *mut std_shared_ptr_Item_,
    args: RvalueRef<std_shared_ptr_Item_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_Item_>;
    let args = args.as_ptr() as *mut std_shared_ptr_Item_;
    {
        let __p: *mut std_shared_ptr_Item_ = (object as *mut ::libc::c_void).cast();
        std_shared_ptr_Item_::constructor_11(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_141(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_142(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_destroy_143(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_144(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>>,
    mut object: *mut std_unique_ptr_Item__std_default_delete_Item__,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_Item__std_default_delete_Item__>;
    <std_unique_ptr_Item__std_default_delete_Item__ as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*object),
    ));
}
pub unsafe fn allocator_destroy_145(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_Item_>>,
    mut object: *mut std_shared_ptr_Item_,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_Item_>;
    <std_shared_ptr_Item_ as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub unsafe fn allocator_destroy_146(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_147(
    _a0: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut object: *mut (i32, Vec<libc::c_char>),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_operator_EqualEqual_148(
    _a0: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    _a1: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    return true;
}
pub unsafe fn basic_string_rbegin_100(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_126: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_126 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rend_101(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_127: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_127 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_erase_99(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_129: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_129 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_128,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (first).bind_lvalue_const(),
                    (__tmp_128).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        let mut __tmp_130 = {
            ({
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (last).bind_lvalue_const(),
                    (first).bind_lvalue_const(),
                );
                __r
            }) as usize
        };
        (*self_).replace_chars(pos, __tmp_130, &[]);
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn stol_89(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i64 {
    let string = string.as_ptr() as *const Vec<libc::c_char>;
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol(begin, &mut after as *mut *mut libc::c_char, base);
    if ((after).cast_const()) == (begin) {
        std::process::abort();
    }
    if (*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE) {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = (((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize;
    }
    return value;
}
pub unsafe fn vector_rbegin_112(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_131: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_131 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rend_113(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_132: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_132 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    type IndirectionResult = LvalueRef<(libc::c_char, libc::c_char)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(libc::c_char, libc::c_char)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (libc::c_char, libc::c_char))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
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
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_char_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_char_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Swappable for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_deque_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_7(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_8(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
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
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Item__std_default_delete_Item__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_Item__std_default_delete_Item__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_Item_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_shared_ptr_Item_::constructor_11(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_char__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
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
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Item_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Discounted_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Bundle_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Bundle_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Bundle_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Bundle_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Bundle_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Discounted_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Discounted_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Discounted_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Discounted_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Item_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Item_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Bundle__std_default_delete_Bundle__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Bundle__std_default_delete_Bundle__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Discounted__std_default_delete_Discounted__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Discounted__std_default_delete_Discounted__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Item__std_default_delete_Item__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Item__std_default_delete_Item__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const next__91);
}
