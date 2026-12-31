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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__ { type DifferenceType = isize ; type ValueType = (i16, u32) ; type Pointer = *mut (i16, u32) ; type Reference = LvalueRef<(i16, u32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__ { type DifferenceType = isize ; type ValueType = (i16, u32) ; type Pointer = *const (i16, u32) ; type Reference = LvalueRef<Const<(i16, u32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__ { type DifferenceType = isize ; type ValueType = ((i32, i64), f64) ; type Pointer = *mut ((i32, i64), f64) ; type Reference = LvalueRef<((i32, i64), f64) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__ { type DifferenceType = isize ; type ValueType = ((i32, i64), f64) ; type Pointer = *const ((i32, i64), f64) ; type Reference = LvalueRef<Const<((i32, i64), f64) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *mut (i32, bool);
    type Reference = LvalueRef<(i32, bool)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *const (i32, bool);
    type Reference = LvalueRef<Const<(i32, bool)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *mut (i32, Point);
    type Reference = LvalueRef<(i32, Point)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *const (i32, Point);
    type Reference = LvalueRef<Const<(i32, Point)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__
{
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *mut (*mut i32, i32);
    type Reference = LvalueRef<(*mut i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__
{
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *const (*mut i32, i32);
    type Reference = LvalueRef<Const<(*mut i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *mut (i64, i32);
    type Reference = LvalueRef<(i64, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_long__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *const (i64, i32);
    type Reference = LvalueRef<Const<(i64, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_short_ {
    __empty: u8,
}
impl std_less_short_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i16>>,
        b: LvalueRef<Const<i16>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_short_);
        let a = (a.as_ptr() as *const i16);
        let b = (b.as_ptr() as *const i16);
        return (((*a) as i32) < ((*b) as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_pair_int__long__ {
    __empty: u8,
}
impl std_less_std_pair_int__long__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i64)>>,
        b: LvalueRef<Const<(i32, i64)>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_pair_int__long__);
        let a = (a.as_ptr() as *const (i32, i64));
        let b = (b.as_ptr() as *const (i32, i64));
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ptr_ {
    __empty: u8,
}
impl std_less_int_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<*mut i32>>,
        b: LvalueRef<Const<*mut i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_ptr_);
        let a = (a.as_ptr() as *const *mut i32);
        let b = (b.as_ptr() as *const *mut i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_long_ {
    __empty: u8,
}
impl std_less_long_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i64>>,
        b: LvalueRef<Const<i64>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_long_);
        let a = (a.as_ptr() as *const i64);
        let b = (b.as_ptr() as *const i64);
        return ((*a) < (*b));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i16>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i16, u32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i16);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<(i32, i64)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const (i32, i64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, bool)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__bool__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *mut (i32, i32));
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
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_5(
                __p,
                RvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_6(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
                RvalueRef::bind(args_4),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_2(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<i32>,
    args_3: RvalueRef<Point>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut Point);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_3(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<*mut i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<*mut i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_2_2(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i64>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i64, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i64);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_long__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *const (i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_7(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let args = (args.as_ptr() as *mut (i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_8(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
    args: LvalueRef<Const<(i16, u32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i16, u32)>);
    let args = (args.as_ptr() as *const (i16, u32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
    args: RvalueRef<(i16, u32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i16, u32)>);
    let args = (args.as_ptr() as *mut (i16, u32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
    args: LvalueRef<Const<((i32, i64), f64)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    let args = (args.as_ptr() as *const ((i32, i64), f64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
    args: RvalueRef<((i32, i64), f64)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    let args = (args.as_ptr() as *mut ((i32, i64), f64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_21(
    allocator: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
    args: LvalueRef<Const<(i32, bool)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, bool)>);
    let args = (args.as_ptr() as *const (i32, bool));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__bool__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_22(
    allocator: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
    args: RvalueRef<(i32, bool)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, bool)>);
    let args = (args.as_ptr() as *mut (i32, bool));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__bool__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_23(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    args: LvalueRef<Const<(i32, Point)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let args = (args.as_ptr() as *const (i32, Point));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_1_4(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_24(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    args: RvalueRef<(i32, Point)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let args = (args.as_ptr() as *mut (i32, Point));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Point__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_1_5(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    args: LvalueRef<Const<(*mut i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    let args = (args.as_ptr() as *const (*mut i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    args: RvalueRef<(*mut i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    let args = (args.as_ptr() as *mut (*mut i32, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_27(
    allocator: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
    args: LvalueRef<Const<(i64, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i64, i32)>);
    let args = (args.as_ptr() as *const (i64, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_long__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_28(
    allocator: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
    args: RvalueRef<(i64, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i64, i32)>);
    let args = (args.as_ptr() as *mut (i64, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_long__int__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_29(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_30(
    allocator: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i16, u32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_31(
    allocator: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_32(
    allocator: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, bool)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_33(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_34(
    allocator: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_35(
    allocator: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_long__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i64, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_36(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_37(
    __return: *mut CxxAllocator<(i16, u32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i16, u32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_38(
    __return: *mut CxxAllocator<((i32, i64), f64)>,
    allocator: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_39(
    __return: *mut CxxAllocator<(i32, bool)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, bool)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_40(
    __return: *mut CxxAllocator<(i32, Point)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Point)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_41(
    __return: *mut CxxAllocator<(*mut i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_42(
    __return: *mut CxxAllocator<(i64, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i64, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_43(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_44(
    a: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i16, u32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i16, u32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_45(
    a: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
    b: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    let b = (b.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_46(
    a: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, bool)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, bool)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_47(
    a: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Point)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_48(
    a: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_49(
    a: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i64, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i64, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_50(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_51(
    a: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i16, u32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i16, u32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_52(
    a: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
    b: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    let b = (b.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_53(
    a: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, bool)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, bool)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_54(
    a: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Point)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Point)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_55(
    a: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_56(
    a: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i64, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i64, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_57(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_58(
    allocator: LvalueRef<CxxAllocator<(i16, u32)>>,
    other: LvalueRef<CxxAllocator<(i16, u32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i16, u32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i16, u32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_59(
    allocator: LvalueRef<CxxAllocator<((i32, i64), f64)>>,
    other: LvalueRef<CxxAllocator<((i32, i64), f64)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<((i32, i64), f64)>);
    let other = (other.as_ptr() as *mut CxxAllocator<((i32, i64), f64)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_60(
    allocator: LvalueRef<CxxAllocator<(i32, bool)>>,
    other: LvalueRef<CxxAllocator<(i32, bool)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, bool)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, bool)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_61(
    allocator: LvalueRef<CxxAllocator<(i32, Point)>>,
    other: LvalueRef<CxxAllocator<(i32, Point)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Point)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, Point)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_62(
    allocator: LvalueRef<CxxAllocator<(*mut i32, i32)>>,
    other: LvalueRef<CxxAllocator<(*mut i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(*mut i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(*mut i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_63(
    allocator: LvalueRef<CxxAllocator<(i64, i32)>>,
    other: LvalueRef<CxxAllocator<(i64, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i64, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i64, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_64(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_65(
    allocator: LvalueRef<CxxAllocator<(i16, u32)>>,
    other: LvalueRef<Const<CxxAllocator<(i16, u32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i16, u32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i16, u32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_66(
    allocator: LvalueRef<CxxAllocator<((i32, i64), f64)>>,
    other: LvalueRef<Const<CxxAllocator<((i32, i64), f64)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<((i32, i64), f64)>);
    let other = (other.as_ptr() as *const CxxAllocator<((i32, i64), f64)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_67(
    allocator: LvalueRef<CxxAllocator<(i32, bool)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, bool)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, bool)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, bool)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_68(
    allocator: LvalueRef<CxxAllocator<(i32, Point)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Point)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Point)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, Point)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_69(
    allocator: LvalueRef<CxxAllocator<(*mut i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(*mut i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(*mut i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(*mut i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_70(
    allocator: LvalueRef<CxxAllocator<(i64, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i64, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i64, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i64, i32)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_short__unsigned_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_short__unsigned_int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i16, u32)>>) -> LvalueRef<Const<i16>> {
        let value = (value.as_ptr() as *const (i16, u32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_pair_int__long___double_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_pair_int__long___double_ {
    pub unsafe fn key(value: LvalueRef<Const<((i32, i64), f64)>>) -> LvalueRef<Const<(i32, i64)>> {
        let value = (value.as_ptr() as *const ((i32, i64), f64));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__bool_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__bool_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, bool)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, bool));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__Point_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Point_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Point)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Point));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int_ptr__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int_ptr__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(*mut i32, i32)>>) -> LvalueRef<Const<*mut i32>> {
        let value = (value.as_ptr() as *const (*mut i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_long__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_long__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i64, i32)>>) -> LvalueRef<Const<i64>> {
        let value = (value.as_ptr() as *const (i64, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_29 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
    pub __allocator_: *mut CxxAllocator<(i16, u32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i16, u32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i16, u32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  = ( * this ) . __node_ ; __cpp2rust_delete_30 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
    pub __allocator_: *mut CxxAllocator<((i32, i64), f64)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<((i32, i64), f64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<((i32, i64), f64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = ( * this ) . __node_ ; __cpp2rust_delete_31 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__,
    pub __allocator_: *mut CxxAllocator<(i32, bool)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, bool)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, bool)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__  = ( * this ) . __node_ ; __cpp2rust_delete_32 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__,
    pub __allocator_: *mut CxxAllocator<(i32, Point)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Point)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, Point)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = ( * this ) . __node_ ; __cpp2rust_delete_33 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
    pub __allocator_: *mut CxxAllocator<(*mut i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(*mut i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(*mut i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = ( * this ) . __node_ ; __cpp2rust_delete_34 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_long__int__,
    pub __allocator_: *mut CxxAllocator<(i64, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i64, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i64, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_long__int__  = ( * this ) . __node_ ; __cpp2rust_delete_35 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___std_allocator_std_pair_const_short__unsigned_int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___std_allocator_std_pair_const_std_pair_int__long___double___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___std_allocator_std_pair_const_int__bool___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___std_allocator_std_pair_const_int__Point___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int____ { position : <std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___std_allocator_std_pair_int_ptrconst__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___std_allocator_std_pair_const_long__int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(((*args_0), (*args_1)));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_7(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_8(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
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
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i16, u32)>>) {
        let args = (args.as_ptr() as *const (i16, u32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i16, u32)>) {
        let args = (args.as_ptr() as *mut (i16, u32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i16>,
    ) {
        let key = (key.as_ptr() as *mut i16);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_u32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i16, u32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<((i32, i64), f64)>>) {
        let args = (args.as_ptr() as *const ((i32, i64), f64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<((i32, i64), f64)>) {
        let args = (args.as_ptr() as *mut ((i32, i64), f64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<(i32, i64)>>,
    ) {
        let key = (key.as_ptr() as *const (i32, i64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            Constructor::construct(
                (&raw mut (*&raw mut (*this).value).0),
                ((key).bind_lvalue_const(),),
            );
            (&raw mut (*&raw mut (*this).value).1).write(0_f64);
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
pub struct std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: ((i32, i64), f64),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, bool)>>) {
        let args = (args.as_ptr() as *const (i32, bool));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, bool)>) {
        let args = (args.as_ptr() as *mut (i32, bool));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(false);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, bool),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__bool__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__bool__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: LvalueRef<Const<(i32, Point)>>) {
        let args = (args.as_ptr() as *const (i32, Point));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: RvalueRef<(i32, Point)>) {
        let args = (args.as_ptr() as *mut (i32, Point));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Point::constructor_2(&raw mut (*&raw mut (*this).value).1, (*args_2), (*args_3));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<Point>::default());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<i32>,
        args: RvalueRef<Point>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut Point);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Point),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Point__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Point__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__)
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(*mut i32, i32)>>) {
        let args = (args.as_ptr() as *const (*mut i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(*mut i32, i32)>) {
        let args = (args.as_ptr() as *mut (*mut i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<*mut i32>>,
    ) {
        let key = (key.as_ptr() as *const *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<*mut i32>,
    ) {
        let key = (key.as_ptr() as *mut *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (*mut i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i64, i32)>>) {
        let args = (args.as_ptr() as *const (i64, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i64, i32)>) {
        let args = (args.as_ptr() as *mut (i64, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i64>,
    ) {
        let key = (key.as_ptr() as *mut i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i64, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_long__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_long__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_long__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_long__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_71(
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
pub unsafe fn __cpp2rust_tree_previous_72(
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
pub unsafe fn __cpp2rust_tree_replace_73(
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
pub unsafe fn __cpp2rust_tree_rotate_left_74(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_73(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_75(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_73(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_76(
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
                __cpp2rust_tree_rotate_left_74(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_75(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_75(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_74(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_77(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_78(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_71(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_72(link);
    }
    let mut child: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut parent: *mut std___cpp2rust_tree_link = std::ptr::null_mut();
    let mut was_black: bool = false;
    if (((*link).left).is_null()) || (((*link).right).is_null()) {
        child = if !(((*link).left).is_null()) {
            (*link).left
        } else {
            (*link).right
        };
        parent = (*link).parent;
        was_black = !((*link).red);
        __cpp2rust_tree_replace_73(header, link, child);
    } else {
        let mut next: *mut std___cpp2rust_tree_link = (*link).right;
        'loop_: while !(((*next).left).is_null()) {
            next = (*next).left;
        }
        child = (*next).right;
        was_black = !((*next).red);
        if (((*next).parent) == (link)) {
            parent = next;
        } else {
            parent = (*next).parent;
            __cpp2rust_tree_replace_73(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_73(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_77((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_74(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_77(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_77(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_77(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_75(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_74(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_75(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_77(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_77(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_77(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_74(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_75(header, parent);
        }
        break;
    }
    if !((child).is_null()) {
        (*child).red = false;
    }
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
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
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
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_previous_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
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
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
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
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i16, u32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i16, u32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
            .value as *mut (i16, u32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (i16, u32);
    type Pointer = *mut (i16, u32);
    type Reference = LvalueRef<(i16, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i16, u32)>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (i16, u32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__))
            .value as *mut (i16, u32))
            .cast_const();
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (i16, u32);
    type Pointer = *const (i16, u32);
    type Reference = LvalueRef<Const<(i16, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<((i32, i64), f64)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut ((i32, i64), f64) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__))
            .value as *mut ((i32, i64), f64));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type DifferenceType = isize;
    type ValueType = ((i32, i64), f64);
    type Pointer = *mut ((i32, i64), f64);
    type Reference = LvalueRef<((i32, i64), f64)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_
{
    type DifferenceType = isize;
    type ValueType = ((i32, i64), f64);
    type Pointer = *const ((i32, i64), f64);
    type Reference = LvalueRef<Const<((i32, i64), f64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, bool)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__bool__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, bool) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__bool__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__))
            .value as *mut (i32, bool));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *mut (i32, bool);
    type Reference = LvalueRef<(i32, bool)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, bool);
    type Pointer = *const (i32, bool);
    type Reference = LvalueRef<Const<(i32, bool)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Point)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Point__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Point) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Point__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__))
            .value as *mut (i32, Point));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *mut (i32, Point);
    type Reference = LvalueRef<(i32, Point)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Point);
    type Pointer = *const (i32, Point);
    type Reference = LvalueRef<Const<(i32, Point)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(*mut i32, i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (*mut i32, i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__))
            .value as *mut (*mut i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *mut (*mut i32, i32);
    type Reference = LvalueRef<(*mut i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    type DifferenceType = isize;
    type ValueType = (*mut i32, i32);
    type Pointer = *const (*mut i32, i32);
    type Reference = LvalueRef<Const<(*mut i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i64, i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_long__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i64, i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_long__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__))
            .value as *mut (i64, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_71((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *mut (i64, i32);
    type Reference = LvalueRef<(i64, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *const (i64, i32);
    type Reference = LvalueRef<Const<(i64, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_79(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_80(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_81(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_82(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_84(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_85(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_86(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_87(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_88(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_89(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_90(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_91(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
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
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_36 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_71 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_82 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & last ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_82 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; operator_ne_85 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_2, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) ), |range| std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::equal_range_62 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_47 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__upper_bound_80_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_tree_erase_78 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_29 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_43 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_87 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_6, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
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
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn emplace_44_struct_std_pair_int__int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , args: RvalueRef<(i32, i32) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); ( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( args ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , __return , _node , ) } ) ;
return ;
;
} pub unsafe fn emplace_hint_45_int_int ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { let _args_0: *mut i32  = args_1 ; let _args_1: *mut i32  = args_2 ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_int_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( _args_0 ) , RvalueRef ::bind ( _args_1 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , hint , _node , ) } ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) } ) ;
} unsafe fn __new_75_struct_std_pair_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut i32 ); return ( { let _args_1: *mut i32  = args_0 ; let _args_2: *mut i32  = args_1 ; __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_15 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_64 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_50 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_57 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_short_,
    allocator_: CxxAllocator<(i16, u32)>,
}
impl std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_short_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_37 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_71 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); if { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = & first ; temporary!(__tmp_7 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_81 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = & last ; temporary!(__tmp_8 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_81 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ) } { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = & first ; operator_ne_86 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_9, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __tmp_9, LvalueRef::bind(temporary!(__tmp_10 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_) ), |range| std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::equal_range_62 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_47 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__find_81_short ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__lower_bound_79_short ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__upper_bound_80_short ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_) , key: LvalueRef<Const<i16 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); __return .write ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); __cpp2rust_tree_erase_78 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); __cpp2rust_delete_30 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); if ( { let _a: *const CxxAllocator<(i16, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i16, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_44 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & position ; temporary!(__tmp_11 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_83 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) } ) } { 'for_body: { { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__new_75_struct_std_pair_const_short__unsigned_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i16, u32) ) ) ) , ) ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i16 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ) . value ) , ) ).as_ptr() as *const i16 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i16 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i16 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i16 ) ) , ) ;
;
;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); { return { temporary!(__tmp_13: (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_13, std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_13 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__new_75_const_struct_std_pair_const_short__unsigned_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_short ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i16 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i16 ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_short__unsigned_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i16, u32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let args = (args.as_ptr() as *const (i16, u32) ); return __cpp2rust_new_node_17 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_short__unsigned_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i16, u32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let args = (args.as_ptr() as *mut (i16, u32) ); return __cpp2rust_new_node_18 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let key = (key.as_ptr() as *const i16 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__lower_bound_79_short ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_short_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i16 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i16, u32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i16, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_65 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i16, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i16, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_51 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i16, u32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i16, u32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_58 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_pair_int__long__,
    allocator_: CxxAllocator<((i32, i64), f64)>,
}
impl std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_pair_int__long__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_38 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, i64) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let key = (key.as_ptr() as *const (i32, i64) ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__lower_bound_79_struct_std_pair_int__long_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); __cpp2rust_delete_31 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); if ( { let _a: *const CxxAllocator<((i32, i64), f64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<((i32, i64), f64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = & position ; temporary!(__tmp_14 = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_88 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) } ) } { 'for_body: { { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__new_75_struct_std_pair_const_struct_std_pair_int__long___double_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut ((i32, i64), f64) ) ) ) , ) ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<(i32, i64) >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ ) ) . value ) , ) ).as_ptr() as *const (i32, i64) ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i64) >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let key = (key.as_ptr() as *const (i32, i64) ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i64) ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i64) ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const (i32, i64) ) ) , ) ;
;
;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); { return { temporary!(__tmp_16: (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_16, std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_16 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__new_75_const_struct_std_pair_const_struct_std_pair_int__long___double__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_struct_std_pair_int__long__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<(i32, i64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const (i32, i64) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_struct_std_pair_int__long___double__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<((i32, i64), f64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let args = (args.as_ptr() as *const ((i32, i64), f64) ); return __cpp2rust_new_node_19 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_struct_std_pair_int__long___double_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<((i32, i64), f64) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let args = (args.as_ptr() as *mut ((i32, i64), f64) ); return __cpp2rust_new_node_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_struct_std_pair_int__long_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i64) >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let key = (key.as_ptr() as *const (i32, i64) ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const (i32, i64) ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<((i32, i64), f64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<((i32, i64), f64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_66 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<((i32, i64), f64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<((i32, i64), f64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_52 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<((i32, i64), f64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<((i32, i64), f64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_59 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, bool)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_39 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); __cpp2rust_delete_32 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); if ( { let _a: *const CxxAllocator<(i32, bool)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, bool)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = & position ; temporary!(__tmp_17 = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_84 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_17 ) , ) } ) } { 'for_body: { { temporary!(__tmp_18: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_18 = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__  = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__new_75_struct_std_pair_const_int___Bool_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, bool) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__bool__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__bool__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); { return { temporary!(__tmp_19: (std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_19, std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_19 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__bool__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__new_75_const_struct_std_pair_const_int___Bool__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__bool__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__bool__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int___Bool__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, bool) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let args = (args.as_ptr() as *const (i32, bool) ); return __cpp2rust_new_node_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int___Bool_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, bool) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__bool__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let args = (args.as_ptr() as *mut (i32, bool) ); return __cpp2rust_new_node_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, bool)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, bool)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_67 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, bool)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, bool)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_53 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, bool)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, bool)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_60 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Point)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_40 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); __cpp2rust_delete_33 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); if ( { let _a: *const CxxAllocator<(i32, Point)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Point)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_20: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = & position ; temporary!(__tmp_20 = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_89 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_20 ) , ) } ) } { 'for_body: { { temporary!(__tmp_21: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_21 = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__new_75_struct_std_pair_const_int__struct_Point_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Point) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Point__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Point__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); { return { temporary!(__tmp_22: (std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_22, std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_22 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Point__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__new_75_const_struct_std_pair_const_int__struct_Point__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Point__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Point__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); let args_3 = (args_3.as_ptr() as *mut i32 ); return ( { let _args_3: *mut i32  = args_2 ; let _args_4: *mut i32  = args_3 ; __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( _args_3 ) , RvalueRef ::bind ( _args_4 ) , ) } ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_ref_struct_Point ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<i32 >, args_2: RvalueRef<Point >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut Point ); return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_Point__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Point) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let args = (args.as_ptr() as *const (i32, Point) ); return __cpp2rust_new_node_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_Point_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Point) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Point__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let args = (args.as_ptr() as *mut (i32, Point) ); return __cpp2rust_new_node_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, Point)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Point)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_68 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, Point)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Point)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_54 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, Point)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Point)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_61 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_ptr_,
    allocator_: CxxAllocator<(*mut i32, i32)>,
}
impl std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ptr_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_41 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<*mut i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let key = (key.as_ptr() as *const *mut i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__lower_bound_79_int_ptr ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); __cpp2rust_delete_34 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); if ( { let _a: *const CxxAllocator<(*mut i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(*mut i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_23: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = & position ; temporary!(__tmp_23 = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_90 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_23 ) , ) } ) } { 'for_body: { { temporary!(__tmp_24: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_24 = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__new_75_struct_std_pair_int_ptrconst__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (*mut i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<*mut i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ ) ) . value ) , ) ).as_ptr() as *const *mut i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<*mut i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let key = (key.as_ptr() as *const *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const *mut i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const *mut i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const *mut i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); { return { temporary!(__tmp_25: (std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_25, std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_25 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__new_75_const_struct_std_pair_int_ptrconst__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base) as *const std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_ptrconst_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<*mut i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const *mut i32 ); return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_ptr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<*mut i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut *mut i32 ); return __cpp2rust_new_node_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_int_ptrconst__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(*mut i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let args = (args.as_ptr() as *const (*mut i32, i32) ); return __cpp2rust_new_node_25 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_int_ptrconst__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(*mut i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let args = (args.as_ptr() as *mut (*mut i32, i32) ); return __cpp2rust_new_node_26 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int_ptr ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<*mut i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let key = (key.as_ptr() as *const *mut i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ptr_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const *mut i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(*mut i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(*mut i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_69 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(*mut i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(*mut i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_55 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(*mut i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(*mut i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_62 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_long_,
    allocator_: CxxAllocator<(i64, i32)>,
}
impl std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_long_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_42 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let key = (key.as_ptr() as *const i64 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__lower_bound_79_long ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); __cpp2rust_delete_35 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); if ( { let _a: *const CxxAllocator<(i64, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i64, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_26: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = & position ; temporary!(__tmp_26 = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_91 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_26 ) , ) } ) } { 'for_body: { { temporary!(__tmp_27: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_long__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_27 = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_long__int__  = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__new_75_struct_std_pair_const_long__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i64, i32) ) ) ) , ) ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i64 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_long__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_long__int__ ) ) . value ) , ) ).as_ptr() as *const i64 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let key = (key.as_ptr() as *const i64 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_72 ( parent , ) ;
} return if std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i64 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_76 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_long__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i64 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i64 ) ) , ) ;
;
;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_long__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); { return { temporary!(__tmp_28: (std___cpp2rust_tree_iterator_std_pair_const_long__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_28, std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_28 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_long__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_long__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__new_75_const_struct_std_pair_const_long__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_long__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_long__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_long ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i64 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i64 ); return __cpp2rust_new_node_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_long__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i64, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let args = (args.as_ptr() as *const (i64, i32) ); return __cpp2rust_new_node_27 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_long__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i64, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_long__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let args = (args.as_ptr() as *mut (i64, i32) ); return __cpp2rust_new_node_28 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i64 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let key = (key.as_ptr() as *const i64 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_long_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i64 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i64, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i64, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_70 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i64, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i64, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_56 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i64, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i64, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_63 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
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
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ) -> *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_29: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_29, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_29 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_30: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_30, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_30 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_31: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
                    &position;
                temporary!(__tmp_31 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_eq_79(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_31))
            })
        } {
            std::process::abort();
        }
        return LvalueRef::bind(
            &mut (*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const position),
            ))
            .1,
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _key: *mut i32 = key;
            let _args: *mut i32 = value;
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , )
        });
        return;
    }
    pub unsafe fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_32: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_32 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_32 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_33: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_33 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_33 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_34: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_34 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut i32  = key ; let _args_2: *mut i32  = args ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_34 ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_35: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_35 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_35 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_short__unsigned_int__value_compare {
    compare_: std_less_short_,
}
impl std_map_short__unsigned_int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { pub __base : std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ , }
impl Upcast<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_> for std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { unsafe fn upcast(__p: *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ) -> *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ) } }
impl Downcast<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___> for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_ ) -> *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___  { (derived_ptr!(__p, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___, __base) as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ) } }
impl std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i16 >, ) -> LvalueRef<u32 > { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *mut i16 ); return LvalueRef ::bind ( { temporary!(__tmp_36: (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_36, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_36 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> LvalueRef<u32 > { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *const i16 ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_37: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & position ; temporary!(__tmp_37 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_80 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_37 ) , ) } ) } { std::process::abort() ;
} return LvalueRef ::bind ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , ) ) ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) , key: RvalueRef<i16 >, ) { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *mut i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::__try_emplace_12_short ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_short ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_, bool) , key: RvalueRef<i16 >, ) { let this = (this.as_ptr() as *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ ); let key = (key.as_ptr() as *mut i16 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_38: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  = ( { temporary!(__tmp_38 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__new_75_struct_std___cpp2rust_mapped_short ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_38 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_pair_int__long___double__value_compare {
    compare_: std_less_std_pair_int__long__,
}
impl std_map_std_pair_int__long___double__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { pub __base : std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ , }
impl Upcast<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_> for std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { unsafe fn upcast(__p: *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ) -> *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ) } }
impl Downcast<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___> for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_ ) -> *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___  { (derived_ptr!(__p, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___, __base) as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ) } }
impl std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<(i32, i64) >>, ) -> LvalueRef<f64 > { let this = (this.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); let key = (key.as_ptr() as *const (i32, i64) ); return LvalueRef ::bind ( { temporary!(__tmp_39: (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_39, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_39 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) , key: LvalueRef<Const<(i32, i64) >>, ) { let this = (this.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); let key = (key.as_ptr() as *const (i32, i64) ); std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___::__try_emplace_12_const_struct_std_pair_int__long__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_struct_std_pair_int__long__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_, bool) , key: LvalueRef<Const<(i32, i64) >>, ) { let this = (this.as_ptr() as *mut std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ ); let key = (key.as_ptr() as *const (i32, i64) ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_40: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  = ( { temporary!(__tmp_40 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__new_75_struct_std___cpp2rust_mapped_const_struct_std_pair_int__long__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_40 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__bool__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__bool__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_> for std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ { unsafe fn upcast(__p: *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ) } }
impl Downcast<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___> for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_ ) -> *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___  { (derived_ptr!(__p, std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___, __base) as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ ) } }
impl std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<bool> {
        let this = (this.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_41: (std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_41, std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_41 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_42: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__bool__  = ( { temporary!(__tmp_42 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_42 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Point__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Point__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_> for std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ { unsafe fn upcast(__p: *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ) } }
impl Downcast<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___> for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_ ) -> *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___  { (derived_ptr!(__p, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___, __base) as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ ) } }
impl std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<Point> {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_43: (std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_43, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_43 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ );
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn emplace_7_int_ref_struct_Point_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<i32>,
        value: RvalueRef<Point>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut Point);
        std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::__try_emplace_12_int_ref_struct_Point ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        ({
            let _args_1: *mut i32 = args_1;
            let _args_2: *mut i32 = args_2;
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::__try_emplace_12_const_int_ref_int_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , )
        });
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_44: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = ( { temporary!(__tmp_44 = <std___cpp2rust_mapped >::default() ); let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_44 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_45: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = ( { temporary!(__tmp_45 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_45 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_ref_struct_Point(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool,
        ),
        key: LvalueRef<i32>,
        args: RvalueRef<Point>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut Point);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_46: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Point__  = ( { temporary!(__tmp_46 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__new_75_struct_std___cpp2rust_mapped_int_ref_struct_Point ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_46 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int_ptr__int__value_compare {
    compare_: std_less_int_ptr_,
}
impl std_map_int_ptr__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ { pub __base : std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ , }
impl Upcast<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_> for std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ { unsafe fn upcast(__p: *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ ) -> *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ) } }
impl Downcast<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___> for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_ ) -> *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___  { (derived_ptr!(__p, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___, __base) as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ ) } }
impl std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<*mut i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *const *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_47: (std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_47, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_47 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn operator_index_4(
        this: LvalueRef<Self>,
        key: RvalueRef<*mut i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *mut *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_48: (std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_48, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_48 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: LvalueRef<Const<*mut i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *const *mut i32);
        std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::__try_emplace_12_int_ptrconst_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: RvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *mut *mut i32);
        std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::__try_emplace_12_int_ptr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_ptrconst_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: LvalueRef<Const<*mut i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *const *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_49: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = ( { temporary!(__tmp_49 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__new_75_struct_std___cpp2rust_mapped_int_ptrconst_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_49 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_ptr(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
            bool,
        ),
        key: RvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ );
        let key = (key.as_ptr() as *mut *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_50: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  = ( { temporary!(__tmp_50 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__new_75_struct_std___cpp2rust_mapped_int_ptr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_50 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_long__int__value_compare {
    compare_: std_less_long_,
}
impl std_map_long__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ { pub __base : std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ , }
impl Upcast<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_> for std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ { unsafe fn upcast(__p: *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ ) -> *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ) } }
impl Downcast<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___> for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_ ) -> *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___  { (derived_ptr!(__p, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___, __base) as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ ) } }
impl std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i64>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        let key = (key.as_ptr() as *mut i64);
        return LvalueRef::bind({
            temporary!(__tmp_51: (std___cpp2rust_tree_iterator_std_pair_const_long__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_51, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_51 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
            bool,
        ),
        key: RvalueRef<i64>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        let key = (key.as_ptr() as *mut i64);
        std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___::__try_emplace_12_long ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_long(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
            bool,
        ),
        key: RvalueRef<i64>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___);
        let key = (key.as_ptr() as *mut i64);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_52: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_long__int__  = ( { temporary!(__tmp_52 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__new_75_struct_std___cpp2rust_mapped_long ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_52 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___std_allocator_std_pair_const_long__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
pub unsafe fn foo_92(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_93(x: LvalueRef<u32>) {
    let x = (x.as_ptr() as *mut u32);
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_94(x: LvalueRef<i32>) {
    let x = (x.as_ptr() as *mut i32);
    (*x).postfix_inc();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe { Point { x: 0, y: 0 } }
    }
}
pub unsafe fn map_scalar_keys_95() {
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & i ) , ) ).as_ptr() as *mut i32 ) ) = ( ( i ) * ( i ) ) ;
            }
            i.prefix_inc();
        }
    }
    let mut key: i32 = 3;
    {
        temporary!(__tmp_53: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ) && ( ( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) ) ) ) ) , ) ) ).1 ) == ( 9 ) ) ) ))
    };
    {
        temporary!(__tmp_54: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_48 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) ) == ( 1_usize ) ) ) && ( ( { temporary!(__tmp_54 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) ); temporary!(__tmp_55 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ); operator_eq_79 ( LvalueRef ::bind ( & mut __tmp_54 ) , LvalueRef ::bind ( & mut __tmp_55 ) , ) } ) ) ))
    };
    {
        temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
        ( * ((( { let _key: *const i32  = & ( * ((( { temporary!(__tmp_56 = 2 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_56 ) , ) } ) ).as_ptr() as *mut i32 ) ) ; std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( _key ) , ) } ) ).as_ptr() as *mut i32 ) ) = 77
    };
    ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) .postfix_inc() ;
    {
        temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_58: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( ( * ((( { temporary!(__tmp_57 = 4 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_57 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 77 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_58 = 3 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_58 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 1 ) ) ) ))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::constructor_1());
    {
        temporary!(__tmp_59: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_59 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_59 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 1_u32
    };
    {
        temporary!(__tmp_60: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_60 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_60 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 2_u32
    };
    {
        temporary!(__tmp_61: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_61 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_61 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 3_u32
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_62: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_62 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_62 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 1_u32 ) ) ))
    };
    {
        temporary!(__tmp_63: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_63 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_63 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 2_u32 ) ) ))
    };
    {
        temporary!(__tmp_64: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_64 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_64 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 3_u32 ) ) ))
    };
    let mut x: i32 = 4;
    {
        temporary!(__tmp_65: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_65 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_65 ) , ) } ) ).as_ptr() as *mut u32 ) ) = ( x as u32 )
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_66: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_66 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_66 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 1_u32 ) ) ))
    };
    {
        temporary!(__tmp_67: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_67 = 1_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_67 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    {
        temporary!(__tmp_68: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_68 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_68 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 3_u32 ) ) ))
    };
    {
        temporary!(__tmp_69: i16 = ZeroInitialization::zero_init());
        foo_92 ( ( * ((( { temporary!(__tmp_69 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_69 ) , ) } ) ).as_ptr() as *mut u32 ) ) , )
    };
    {
        temporary!(__tmp_70: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_70 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_70 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 1_u32 ) ) ))
    };
    {
        temporary!(__tmp_71: i16 = ZeroInitialization::zero_init());
        bar_93 ( LvalueRef ::bind ( & mut ( * ((( { temporary!(__tmp_71 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_71 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) , )
    };
    {
        temporary!(__tmp_72: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_72 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_72 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    {
        temporary!(__tmp_73: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_74: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_75: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_73 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_73 ) , ) } ) ).as_ptr() as *mut u32 ) ) = ( ( * ((( { temporary!(__tmp_74 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_74 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) . wrapping_add ( ( * ((( { temporary!(__tmp_75 = 2_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_75 ) , ) } ) ).as_ptr() as *mut u32 ) ) )
    };
    {
        temporary!(__tmp_76: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_76 = 0_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_76 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 5_u32 ) ) ))
    };
    let mut end : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
    let mut it: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = {
        temporary!(__tmp_77: i16 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_77 = 1_i16);
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_77 ) , )
        })
    };
    object!(
        const_it,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |const_it| {
            temporary!(__tmp_79: i16 = ZeroInitialization::zero_init());
            temporary!(__tmp_78: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                const_it,
                LvalueRef::bind(temporary!(
                    __tmp_78 = ({
                        temporary!(__tmp_79 = 10_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_79 ) , )
                    })
                )),
            )
        }
    );
    let mut x1: u32 = if ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ =
            &it;
        operator_eq_80(LvalueRef::bind(_a), LvalueRef::bind(&end))
    }) {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::operator_arrow(
            LvalueRef::bind(&raw const it),
        ))
        .1
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = if ({
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
            &const_it;
        operator_eq_81(LvalueRef::bind(_a), LvalueRef::bind(&end))
    }) {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::operator_arrow(
            LvalueRef::bind(&raw const const_it),
        ))
        .1
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = if {
        temporary!(__tmp_80: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & it ;
            temporary!(__tmp_80 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
            operator_eq_80(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_80))
        })
    } {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::operator_arrow(
            LvalueRef::bind(&raw const it),
        ))
        .1
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = if {
        temporary!(__tmp_81: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
                &const_it;
            temporary!(__tmp_81 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
            operator_eq_81(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_81))
        })
    } {
        0_u32
    } else {
        (*std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::operator_arrow(
            LvalueRef::bind(&raw const const_it),
        ))
        .1
    };
    assert!(((x4) == (0_u32)));
    {
        temporary!(__tmp_82: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_82 = 4_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_82 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 5_u32
    };
    let mut it4: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = {
        temporary!(__tmp_83: i16 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_83 = 4_i16);
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_83 ) , )
        })
    };
    let mut p : *mut u32 = ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it4 ) , ) ) ).1 as *mut u32 ) ;
    let mut x5: u32 = (*p);
    {
        temporary!(__tmp_84: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_84 = 4_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_84 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 5_u32 ) ) ))
    };
    assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it4 ) , ) ) ).1 ) == ( 5_u32 ) ) ));
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    {
        temporary!(__tmp_85: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_85 = 4_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_85 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 6_u32 ) ) ))
    };
    assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it4 ) , ) ) ).1 ) == ( 6_u32 ) ) ));
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(
        const_it4,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |const_it4| {
            temporary!(__tmp_87: i16 = ZeroInitialization::zero_init());
            temporary!(__tmp_86: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                const_it4,
                LvalueRef::bind(temporary!(
                    __tmp_86 = ({
                        temporary!(__tmp_87 = 4_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_87 ) , )
                    })
                )),
            )
        }
    );
    assert!((( ( (( ( * ((std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ :: operator_deref ( LvalueRef::bind(&raw const const_it4 ) , ) ).as_ptr() as *const (i16, u32) ) ) ) ).1 ) == ( 6_u32 ) ) ));
    let r : *mut std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ = & mut m ;
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 4_usize ) ) ));
    {
        temporary!(__tmp_89: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_88: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_90: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_88 = ({
                        temporary!(__tmp_89 = 4_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_89 ) , )
                    })
                );
                temporary!(__tmp_90 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_ne_83(
                    LvalueRef::bind(&mut __tmp_88),
                    LvalueRef::bind(&mut __tmp_90),
                )
            })
        )
    };
    std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_46 ( LvalueRef::bind(&raw mut ( * r ) . __base ) , { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& it4 )) ;
__v } , ) ;
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_92: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_91: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_93: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_91 = ({
                        temporary!(__tmp_92 = 4_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_92 ) , )
                    })
                );
                temporary!(__tmp_93 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_80(
                    LvalueRef::bind(&mut __tmp_91),
                    LvalueRef::bind(&mut __tmp_93),
                )
            })
        )
    };
    {
        temporary!(__tmp_94: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_94 = 7_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_94 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 7_u32
    };
    {
        temporary!(__tmp_95: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_95 = 8_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_95 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 8_u32
    };
    {
        temporary!(__tmp_96: i16 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_96 = 9_i16 ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_96 ) , ) } ) ).as_ptr() as *mut u32 ) ) = 9_u32
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 6_usize ) ) ));
    {
        temporary!(__tmp_97: i16 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_97 = 10_i16);
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_48 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_97 ) , )
            }) == (0_usize))
        )
    };
    let mut key9: i32 = 9;
    {
        temporary!(__tmp_98: i16 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_98 = (key9 as i16));
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_48 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_98 ) , )
            }) == (1_usize))
        )
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 5_usize ) ) ));
    object!(
        cit,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |cit| {
            temporary!(__tmp_100: i16 = ZeroInitialization::zero_init());
            temporary!(__tmp_99: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                cit,
                LvalueRef::bind(temporary!(
                    __tmp_99 = ({
                        temporary!(__tmp_100 = 7_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_100 ) , )
                    })
                )),
            )
        }
    );
    let mut next : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_46 ( LvalueRef::bind(&raw mut m . __base ) , cit , ) ;
    {
        temporary!(__tmp_102: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_101: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & next ;
                temporary!(
                    __tmp_101 = ({
                        temporary!(__tmp_102 = 8_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_102 ) , )
                    })
                );
                operator_eq_80(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_101))
            })
        )
    };
    MoveAssignable::move_assign((& mut next ).bind_lvalue(), (& mut (std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::erase_46 ( LvalueRef::bind(&raw mut m . __base ) , { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& next )) ;
__v } , ) )).bind_rvalue()).as_ptr() ;
    {
        temporary!(__tmp_103: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_  = & next ;
                temporary!(__tmp_103 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_80(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_103))
            })
        )
    };
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const ( * r ) . __base ) , ) ) == ( 3_usize ) ) ));
    {
        temporary!(__tmp_105: i16 = ZeroInitialization::zero_init());
        temporary!(__tmp_104: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_106: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_104 = ({
                        temporary!(__tmp_105 = 8_i16);
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_105 ) , )
                    })
                );
                temporary!(__tmp_106 = std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_80(
                    LvalueRef::bind(&mut __tmp_104),
                    LvalueRef::bind(&mut __tmp_106),
                )
            })
        )
    };
    object!(other_map, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___::constructor_1());
    assert!((( ( std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::size ( LvalueRef::bind(&raw const other_map . __base ) , ) ) == ( 0_usize ) ) ));
    let mut key0: (i32, i64) = ((1), (1 as i64));
    let mut value: f64 = 2_f64;
    ( * ((std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut other_map ) , LvalueRef ::bind ( & key0 ) , ) ).as_ptr() as *mut f64 ) ) = value ;
    value = ( * ((std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut other_map ) , LvalueRef ::bind ( & key0 ) , ) ).as_ptr() as *mut f64 ) ) ;
    assert!((( ( std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double____true_::size ( LvalueRef::bind(&raw const other_map . __base ) , ) ) == ( 1_usize ) ) ));
    assert!((( ( ( * ((std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut other_map ) , LvalueRef ::bind ( & key0 ) , ) ).as_ptr() as *mut f64 ) ) ) == ( value ) ) ));
    assert!((( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 3_usize ) ) ));
    let mut k: i32 = 0;
    {
        temporary!(__tmp_107: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_107 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_107 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 5_u32 ) ) ))
    };
    k.prefix_inc();
    {
        temporary!(__tmp_108: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_108 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_108 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    k.prefix_inc();
    {
        temporary!(__tmp_109: i16 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_109 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_109 ) , ) } ) ).as_ptr() as *mut u32 ) ) ) == ( 4_u32 ) ) ))
    };
    object!(
        m2,
        std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___::constructor_1(
        )
    );
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::size ( LvalueRef::bind(&raw const m2 . __base ) , ) ) == ( 0_usize ) ) ));
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes),
        ()
    ));
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                CxxVector::push_back((&mut indexes).bind_lvalue(), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                CxxVector::push_back((&mut indexes).bind_lvalue(), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                CxxVector::push_back((&mut indexes).bind_lvalue(), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((indexes).size())) {
            'for_body: {
                ( * ((std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: operator_index_3 ( LvalueRef::bind(&raw mut m2 ) , LvalueRef ::bind ( & (*(indexes ).element((( i as usize ) ))) ) , ) ).as_ptr() as *mut bool ) ) = ( ( i ) . wrapping_rem ( 2_u32 ) != 0 ) ;
            }
            i.prefix_inc();
        }
    }
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::size ( LvalueRef::bind(&raw const m2 . __base ) , ) ) == ( (indexes ).size() ) ) ));
    let mut last: i32 = -1_i32;
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::begin_18 ( LvalueRef::bind(&raw mut m2 . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ = std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___std_allocator_std_pair_const_int__bool____true_::end_21 ( LvalueRef::bind(&raw mut m2 . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ =
                &__begin1;
            operator_ne_84(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let pair : *mut (i32, bool) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, bool) ) ) ;
                assert!((((*pair).0) > (last)));
                assert!(((((*pair).1) as i32) == (((*pair).0) % (2))));
                last = (*pair).0;
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    object!(
        m3,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    object!(
        inserted,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |inserted| {
            temporary!(__tmp_110: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_111: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_110 = 1);
                temporary!(__tmp_111 = 2);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m3 ) , inserted , RvalueRef ::bind ( & mut __tmp_110 ) , RvalueRef ::bind ( & mut __tmp_111 ) , )
            })
        }
    );
    assert!((((inserted).1) as bool));
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (inserted).0),
        ))
        .1) == (2))
    );
    object!(
        not_inserted,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |not_inserted| {
            temporary!(__tmp_112: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_113: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_112 = 1);
                temporary!(__tmp_113 = 3);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m3 ) , not_inserted , RvalueRef ::bind ( & mut __tmp_112 ) , RvalueRef ::bind ( & mut __tmp_113 ) , )
            })
        }
    );
    assert!((!((not_inserted).1)));
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (not_inserted).0),
        ))
        .1) == (2))
    );
    {
        temporary!(__tmp_114: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_114 = ((4), (5)));
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::emplace_44_struct_std_pair_int__int_ ( LvalueRef::bind(&raw mut m3 . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_114 ) , )
            });
        }
    };
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const m3 . __base ) , ) ) == ( 2_usize ) ) ));
    {
        temporary!(__tmp_115: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_115 = 1 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m3 ) , RvalueRef ::bind ( & mut __tmp_115 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 2 ) ) ))
    };
    {
        temporary!(__tmp_116: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_116 = 4 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m3 ) , RvalueRef ::bind ( & mut __tmp_116 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 5 ) ) ))
    };
    let mut hinted: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = {
        temporary!(__tmp_117: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_118: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_119: i32 = ZeroInitialization::zero_init());
        ({
            let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = {
                let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_117 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut m3 . __base ) , ) ) )) ;
                __v
            };
            temporary!(__tmp_118 = 6);
            temporary!(__tmp_119 = 7);
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::emplace_hint_45_int_int ( LvalueRef::bind(&raw mut m3 . __base ) , _hint , RvalueRef ::bind ( & mut __tmp_118 ) , RvalueRef ::bind ( & mut __tmp_119 ) , )
        })
    };
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const hinted),
        ))
        .1) == (7))
    );
    let mut key1: i32 = 1;
    object!(
        tried,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |tried| {
            temporary!(__tmp_120: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_120 = 9);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut m3 ) , tried , LvalueRef ::bind ( & key1 ) , RvalueRef ::bind ( & mut __tmp_120 ) , )
            })
        }
    );
    assert!((!((tried).1)));
    assert!(
        (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (tried).0),
        ))
        .1) == (2))
    );
    let mut key8: i32 = 8;
    object!(
        tried_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |tried_new| {
            temporary!(__tmp_121: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_121 = 9);
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut m3 ) , tried_new , LvalueRef ::bind ( & key8 ) , RvalueRef ::bind ( & mut __tmp_121 ) , )
            })
        }
    );
    assert!((((tried_new).1) as bool));
    {
        temporary!(__tmp_122: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_122 = 8 ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m3 ) , RvalueRef ::bind ( & mut __tmp_122 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ))
    };
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const m3 . __base ) , ) ) == ( 4_usize ) ) ));
    object!(points, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::constructor_1());
    object!(
        point_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
            bool
        )),
        |point_new| {
            temporary!(__tmp_123: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_124: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_123 = 3);
                temporary!(__tmp_124 = 4);
                std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::try_emplace_8_int_int ( LvalueRef::bind(&raw mut points ) , point_new , LvalueRef ::bind ( & key1 ) , RvalueRef ::bind ( & mut __tmp_123 ) , RvalueRef ::bind ( & mut __tmp_124 ) , )
            })
        }
    );
    assert!((((point_new).1) as bool));
    {
        temporary!(__tmp_125: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_125 = 1 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_125 ) , ) } ) ).as_ptr() as *mut Point ) ) . x ) == ( 3 ) ) ))
    };
    {
        temporary!(__tmp_126: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_126 = 1 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_126 ) , ) } ) ).as_ptr() as *mut Point ) ) . y ) == ( 4 ) ) ))
    };
    {
        temporary!(__tmp_127: Point = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_127, Point::constructor_2(&raw mut __tmp_127, 5, 6));
                std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::emplace_7_int_ref_struct_Point_0 ( LvalueRef::bind(&raw mut points ) , &raw mut __v , LvalueRef ::bind ( & mut key8 ) , RvalueRef ::bind ( & mut __tmp_127 ) , )
            });
        }
    };
    {
        temporary!(__tmp_128: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_128 = 8 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_128 ) , ) } ) ).as_ptr() as *mut Point ) ) . x ) == ( 5 ) ) ))
    };
    {
        temporary!(__tmp_129: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_129 = 8 ); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(&raw mut points ) , RvalueRef ::bind ( & mut __tmp_129 ) , ) } ) ).as_ptr() as *mut Point ) ) . y ) == ( 6 ) ) ))
    };
    assert!((( ( std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___std_allocator_std_pair_const_int__Point____true_::size ( LvalueRef::bind(&raw const points . __base ) , ) ) == ( 2_usize ) ) ));
    let mut mi : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut m3 . __base ) , ) ;
    let mr: *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
        &mut (*((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
            LvalueRef::bind(&raw mut mi),
        ))
        .as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_));
    assert!(
        (((mr) == (&mut mi as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const mi),
            ))
            .0) == (4)))
    );
    let md: *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
        &mut (*((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_dec_8(
            LvalueRef::bind(&raw mut mi),
        ))
        .as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_));
    assert!(
        (((md) == (&mut mi as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const mi),
            ))
            .0) == (1)))
    );
    k = 0;
    let value_0: *const u32 = {
        temporary!(__tmp_130: i16 = ZeroInitialization::zero_init());
        ((( { temporary!(__tmp_130 = ( k as i16 ) ); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::at_5 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_130 ) , ) } ) ).as_ptr() as *mut u32 )
    };
    assert!((( ( ( ( ( ( ( ( std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___std_allocator_std_pair_const_short__unsigned_int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) . wrapping_add ( ( x1 as usize ) ) ) . wrapping_add ( ( x2 as usize ) ) ) . wrapping_add ( ( x3 as usize ) ) ) . wrapping_add ( ( x4 as usize ) ) ) . wrapping_add ( ( x5 as usize ) ) ) . wrapping_add ( ( ( * value_0 ) as usize ) ) ) == ( 21_usize ) ) ));
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    object!(ptr_counts, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::constructor_1());
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) = 1 ;
    ptr_key = (&mut pk2 as *mut i32);
    ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) = 2 ;
    ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) += 3 ;
    assert!((( ( std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int____true_::size ( LvalueRef::bind(&raw const ptr_counts . __base ) , ) ) == ( 2_usize ) ) ));
    assert!((( ( ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 5 ) ) ));
    ptr_key = (&mut pk1 as *mut i32);
    assert!((( ( ( * ((std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut ptr_counts ) , LvalueRef ::bind ( & ptr_key ) , ) ).as_ptr() as *mut i32 ) ) ) == ( 1 ) ) ));
    {
        temporary!(__tmp_131: *mut i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_131 = ( & mut pk2 as *mut i32 ) ); std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut ptr_counts ) , RvalueRef ::bind ( & mut __tmp_131 ) , ) } ) ).as_ptr() as *mut i32 ) ) += 1
    };
    {
        temporary!(__tmp_132: *mut i32 = ZeroInitialization::zero_init());
        assert!((( ( ( * ((( { temporary!(__tmp_132 = ( & mut pk2 as *mut i32 ) ); std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut ptr_counts ) , RvalueRef ::bind ( & mut __tmp_132 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 6 ) ) ))
    };
    assert!((((pk1) == (0)) && ((pk2) == (0))));
    {
        object!(t, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___::constructor_1());
        {
            temporary!(__tmp_133: i64 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_133 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_133 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 5
        };
        {
            temporary!(__tmp_134: i64 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_134 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_134 ) , ) } ) ).as_ptr() as *mut i32 ) ) += 3
        };
        {
            temporary!(__tmp_135: i64 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_135 = 3_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_135 ) , ) } ) ).as_ptr() as *mut i32 ) ) .postfix_inc()
        };
        let r: *mut i32 = {
            temporary!(__tmp_136: i64 = ZeroInitialization::zero_init());
            & mut ( * ((( { temporary!(__tmp_136 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_136 ) , ) } ) ).as_ptr() as *mut i32 ) )
        };
        (*r) = 6;
        let mut p: *mut i32 = {
            temporary!(__tmp_137: i64 = ZeroInitialization::zero_init());
            ( & mut ( * ((( { temporary!(__tmp_137 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_137 ) , ) } ) ).as_ptr() as *mut i32 ) ) as *mut i32 )
        };
        (*p) = 4;
        {
            temporary!(__tmp_138: i64 = ZeroInitialization::zero_init());
            inc_94 ( LvalueRef ::bind ( & mut ( * ((( { temporary!(__tmp_138 = 3_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_138 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) , )
        };
        {
            temporary!(__tmp_139: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_140: i64 = ZeroInitialization::zero_init());
            swap((((( { temporary!(__tmp_139 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_139 ) , ) } ) ).as_ptr() as *mut i32 ) ).bind_lvalue(), (((( { temporary!(__tmp_140 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_140 ) , ) } ) ).as_ptr() as *mut i32 ) ).bind_lvalue())
        };
        let mut x: i32 = {
            temporary!(__tmp_141: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_142: i64 = ZeroInitialization::zero_init());
            ( ( ( * ((( { temporary!(__tmp_141 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_141 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) + ( ( * ((( { temporary!(__tmp_142 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_142 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) )
        };
        {
            temporary!(__tmp_143: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_144: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_145: i64 = ZeroInitialization::zero_init());
            assert!((( ( ( x ) == ( 10 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_143 = 1_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_143 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 4 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_144 = 2_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_144 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 6 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_145 = 3_i64 ); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut t ) , RvalueRef ::bind ( & mut __tmp_145 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 2 ) ) ) ))
        };
    }
    map_scalar_keys_95();
    return 0;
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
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
        let a = (a.as_ptr() as *mut Self);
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
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(i16, u32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i16, u32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i16, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type IndirectionResult = LvalueRef<((i32, i64), f64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<((i32, i64), f64)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut ((i32, i64), f64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type IndirectionResult = LvalueRef<(i32, bool)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, bool)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, bool))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type IndirectionResult = LvalueRef<(i32, Point)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Point)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Point))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type IndirectionResult = LvalueRef<(*mut i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(*mut i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (*mut i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type IndirectionResult = LvalueRef<(i64, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i64, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i64, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Point {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Point {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    type IndirectionResult = LvalueRef<Const<(i16, u32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i16, u32)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i16, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
