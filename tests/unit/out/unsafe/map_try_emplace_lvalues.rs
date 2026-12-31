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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *mut (i32, Item);
    type Reference = LvalueRef<(i32, Item)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *const (i32, Item);
    type Reference = LvalueRef<Const<(i32, Item)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *mut (i32, u32);
    type Reference = LvalueRef<(i32, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *const (i32, u32);
    type Reference = LvalueRef<Const<(i32, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *mut (i32, *mut i32);
    type Reference = LvalueRef<(i32, *mut i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *const (i32, *mut i32);
    type Reference = LvalueRef<Const<(i32, *mut i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *mut (i32, Held);
    type Reference = LvalueRef<(i32, Held)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *const (i32, Held);
    type Reference = LvalueRef<Const<(i32, Held)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *const (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<Const<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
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
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
    args_4: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
                RvalueRef::bind(args_4),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<u32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, u32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut u32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<u8>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, u32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut u8);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_2(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<*mut i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_2(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_2(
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
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_3(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: *const [i32; 2],
    args_4: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_4(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                args_3,
                RvalueRef::bind(args_4),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: *mut [i32; 2],
    args_4: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_5(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                args_3,
                RvalueRef::bind(args_4),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_6(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_14 ( allocator: LvalueRef<Const<CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: LvalueRef<Const<i32 >>, args_3: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_4: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___::constructor_2_1(__p, ( * args_1 ) , LvalueRef::bind(args_2 ), RvalueRef::bind(args_3 ), RvalueRef::bind(args_4 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: *const [libc::c_char; 9],
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_1(
                __p,
                (*args_1),
                LvalueRef::bind(args_2),
                args_3,
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_2(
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
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args: LvalueRef<Const<(i32, Item)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args = (args.as_ptr() as *const (i32, Item));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args: RvalueRef<(i32, Item)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args = (args.as_ptr() as *mut (i32, Item));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_19(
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_4(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_20(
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_5(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_21(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    args: LvalueRef<Const<(i32, u32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, u32)>);
    let args = (args.as_ptr() as *const (i32, u32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_22(
    allocator: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    args: RvalueRef<(i32, u32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, u32)>);
    let args = (args.as_ptr() as *mut (i32, u32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_23(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
    args: LvalueRef<Const<(i32, *mut i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    let args = (args.as_ptr() as *const (i32, *mut i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_24(
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
    args: RvalueRef<(i32, *mut i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    let args = (args.as_ptr() as *mut (i32, *mut i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args: LvalueRef<Const<(i32, Held)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args = (args.as_ptr() as *const (i32, Held));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_1_7(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    args: RvalueRef<(i32, Held)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let args = (args.as_ptr() as *mut (i32, Held));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Held__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_1_8(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_27 ( allocator: LvalueRef<Const<CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))> >>, args: RvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    let args = (args.as_ptr()
        as *mut (
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_28(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_29(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    args: RvalueRef<(i32, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_30(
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
pub unsafe fn __cpp2rust_delete_31(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, u32)>);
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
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
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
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
pub unsafe fn __cpp2rust_delete_36(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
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
pub unsafe fn __cpp2rust_copied_37(
    __return: *mut CxxAllocator<(i32, Item)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_38(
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
pub unsafe fn __cpp2rust_copied_39(
    __return: *mut CxxAllocator<(i32, u32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, u32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_40(
    __return: *mut CxxAllocator<(i32, *mut i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_41(
    __return: *mut CxxAllocator<(i32, Held)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Held)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_42(
    __return: *mut CxxAllocator<(
        i32,
        (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_43(
    __return: *mut CxxAllocator<(i32, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_44(
    a: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Item)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_45(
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
pub unsafe fn __cpp2rust_same_allocator_46(
    a: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, u32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, u32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_47(
    a: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_48(
    a: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Held)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_49(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_50(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_51(
    a: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Item)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_52(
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
pub unsafe fn __cpp2rust_takes_memory_53(
    a: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, u32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, u32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_54(
    a: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_55(
    a: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Held)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Held)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_56(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                i32,
                (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_57(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_58(
    allocator: LvalueRef<CxxAllocator<(i32, Item)>>,
    other: LvalueRef<CxxAllocator<(i32, Item)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Item)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, Item)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_59(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_60(
    allocator: LvalueRef<CxxAllocator<(i32, u32)>>,
    other: LvalueRef<CxxAllocator<(i32, u32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, u32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, u32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_61(
    allocator: LvalueRef<CxxAllocator<(i32, *mut i32)>>,
    other: LvalueRef<CxxAllocator<(i32, *mut i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, *mut i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, *mut i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_62(
    allocator: LvalueRef<CxxAllocator<(i32, Held)>>,
    other: LvalueRef<CxxAllocator<(i32, Held)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Held)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, Held)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_63(
    allocator: LvalueRef<
        CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    let other = (other.as_ptr()
        as *mut CxxAllocator<(
            i32,
            (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
        )>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_64(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_65(
    allocator: LvalueRef<CxxAllocator<(i32, Item)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Item)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, Item)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_66(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_67(
    allocator: LvalueRef<CxxAllocator<(i32, u32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, u32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, u32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, u32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_68(
    allocator: LvalueRef<CxxAllocator<(i32, *mut i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, *mut i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, *mut i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, *mut i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_69(
    allocator: LvalueRef<CxxAllocator<(i32, Held)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Held)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Held)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, Held)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_70(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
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
pub struct std___cpp2rust_key_of_map_int__Item_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Item_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Item)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Item));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__unsigned_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__unsigned_int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, u32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, u32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ptr_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ptr_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, *mut i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, *mut i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__Held_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__Held_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Held)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Held));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__ { pub unsafe fn key ( value: LvalueRef<Const<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >>, ) -> LvalueRef<Const<i32 >> { let value = (value.as_ptr() as *const (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, Vec<libc::c_char>)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>));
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_30 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__,
    pub __allocator_: *mut CxxAllocator<(i32, Item)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Item)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, Item)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( * this ) . __node_ ; __cpp2rust_delete_31 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
    pub __allocator_: *mut CxxAllocator<(i32, u32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, u32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, u32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = ( * this ) . __node_ ; __cpp2rust_delete_32 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
    pub __allocator_: *mut CxxAllocator<(i32, *mut i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, *mut i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, *mut i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  = ( * this ) . __node_ ; __cpp2rust_delete_33 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__,
    pub __allocator_: *mut CxxAllocator<(i32, Held)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Held)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, Held)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( * this ) . __node_ ; __cpp2rust_delete_34 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , pub __allocator_ : *mut CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  = ( * this ) . __node_ ; __cpp2rust_delete_35 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    pub __allocator_: *mut CxxAllocator<(i32, Vec<libc::c_char>)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_36 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >::default() , } } } }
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
    pub unsafe fn constructor_1_4(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: RvalueRef<(i32, i32)>) {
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_3(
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
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(i32, Item)>>) {
        let args = (args.as_ptr() as *const (i32, Item));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, Item)>) {
        let args = (args.as_ptr() as *mut (i32, Item));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: LvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Item::constructor_2(
                &raw mut (*&raw mut (*this).value).1,
                LvalueRef::bind(args_2),
                (*args_3),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<Item>::default());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Item),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Item__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Item__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(i32, u32)>>) {
        let args = (args.as_ptr() as *const (i32, u32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, u32)>) {
        let args = (args.as_ptr() as *mut (i32, u32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u8);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(((*args) as u32));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, u32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, *mut i32)>>) {
        let args = (args.as_ptr() as *const (i32, *mut i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, *mut i32)>) {
        let args = (args.as_ptr() as *mut (i32, *mut i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<*mut i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut *mut i32);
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
pub struct std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, *mut i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_1_7(this: *mut Self, args: LvalueRef<Const<(i32, Held)>>) {
        let args = (args.as_ptr() as *const (i32, Held));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_1_8(this: *mut Self, args: RvalueRef<(i32, Held)>) {
        let args = (args.as_ptr() as *mut (i32, Held));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_2(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_2(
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
            Held::constructor_2(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<Held>::default());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: *const [i32; 2],
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_3(&raw mut (*&raw mut (*this).value).1, args_2, (*args_3));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_5(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: *mut [i32; 2],
        args_3: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_3(&raw mut (*&raw mut (*this).value).1, args_2, (*args_3));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Held::constructor_2(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Held),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Held__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__Held__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >, ) { let args = (args.as_ptr() as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<i32 >>, args_2: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_3: RvalueRef<i32 >, ) { let key = (key.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_3 = (args_3.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
pair_construct_71 ( &raw mut (*&raw mut (*this).value).1 , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        i32,
        (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
    ) {
        let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, Vec<libc::c_char>)>) {
        let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: *const [libc::c_char; 9],
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write({
                let mut __tmp_0 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_0),
                    (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1)
                .write(std::mem::replace((&mut (*args)), vec![0]));
        };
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
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_72(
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
pub unsafe fn __cpp2rust_tree_previous_73(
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
pub unsafe fn __cpp2rust_tree_replace_74(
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
pub unsafe fn __cpp2rust_tree_rotate_left_75(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_74(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_76(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_74(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_77(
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
                __cpp2rust_tree_rotate_left_75(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_76(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_76(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_75(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_78(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_79(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_72(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_73(link);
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
        __cpp2rust_tree_replace_74(header, link, child);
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
            __cpp2rust_tree_replace_74(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_74(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_78((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_75(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_78(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_78(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_78(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_76(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_75(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_76(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_78(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_78(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_78(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_75(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_76(header, parent);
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
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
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
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Item)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Item__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Item) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Item__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__))
            .value as *mut (i32, Item));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *mut (i32, Item);
    type Reference = LvalueRef<(i32, Item)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Item);
    type Pointer = *const (i32, Item);
    type Reference = LvalueRef<Const<(i32, Item)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, u32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, u32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__))
            .value as *mut (i32, u32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *mut (i32, u32);
    type Reference = LvalueRef<(i32, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, u32);
    type Pointer = *const (i32, u32);
    type Reference = LvalueRef<Const<(i32, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *mut i32)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, *mut i32) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__))
            .value as *mut (i32, *mut i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *mut (i32, *mut i32);
    type Reference = LvalueRef<(i32, *mut i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, *mut i32);
    type Pointer = *const (i32, *mut i32);
    type Reference = LvalueRef<Const<(i32, *mut i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Held)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__Held__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, Held) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__Held__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__))
            .value as *mut (i32, Held));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *mut (i32, Held);
    type Reference = LvalueRef<(i32, Held)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, Held);
    type Pointer = *const (i32, Held);
    type Reference = LvalueRef<Const<(i32, Held)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ) . value as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_72 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_72 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { type DifferenceType = isize ; type ValueType = (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Pointer = *const (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ; type Reference = LvalueRef<Const<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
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
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___))
            .value as *mut (i32, Vec<libc::c_char>));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_72((*this).__link_);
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
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ );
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
pub unsafe fn operator_eq_80(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_81(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_82(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_84(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_85(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>>,
) -> bool {
    let a =
        (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
    let b =
        (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_86(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_87(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_88(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_);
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
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_38 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_72 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_80 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & last ; temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_80 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_2 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; operator_ne_81 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_3, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_3, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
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
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__upper_bound_80_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_tree_erase_79 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_30 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_83 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) } ) } { 'for_body: { { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_6 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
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
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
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
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_7: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_7, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_7 , node , ) ) ) ).0 } ;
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
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_19 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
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
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_66 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_52 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_59 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Item)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_37 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); __cpp2rust_delete_31 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); if ( { let _a: *const CxxAllocator<(i32, Item)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Item)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_44 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = & position ; temporary!(__tmp_8 = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_82 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) } ) } { 'for_body: { { temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_9 = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std_pair_const_int__struct_Item_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Item) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Item__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Item__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); { return { temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_10, std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_10 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Item__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_const_struct_std_pair_const_int__struct_Item__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Item__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Item__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); let args_3 = (args_3.as_ptr() as *mut i32 ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_Item__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Item) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args = (args.as_ptr() as *const (i32, Item) ); return __cpp2rust_new_node_17 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_Item_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Item) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args = (args.as_ptr() as *mut (i32, Item) ); return __cpp2rust_new_node_18 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, Item)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Item)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_65 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, Item)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Item)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_51 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, Item)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Item)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_58 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, u32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_39 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); __cpp2rust_delete_32 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); if ( { let _a: *const CxxAllocator<(i32, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = & position ; temporary!(__tmp_11 = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_84 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) } ) } { 'for_body: { { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_struct_std_pair_const_int__unsigned_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, u32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); { return { temporary!(__tmp_13: (std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_13, std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_13 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_const_struct_std_pair_const_int__unsigned_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<u32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut u32 ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_char_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<u8 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut u8 ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__unsigned_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, u32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let args = (args.as_ptr() as *const (i32, u32) ); return __cpp2rust_new_node_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__unsigned_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, u32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let args = (args.as_ptr() as *mut (i32, u32) ); return __cpp2rust_new_node_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, u32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_67 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_53 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, u32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, u32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_60 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, *mut i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_40 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); __cpp2rust_delete_33 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); if ( { let _a: *const CxxAllocator<(i32, *mut i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, *mut i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_47 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = & position ; temporary!(__tmp_14 = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_85 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) } ) } { 'for_body: { { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__new_75_struct_std_pair_const_int__int_ptr_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, *mut i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); { return { temporary!(__tmp_16: (std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_16, std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_16 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__new_75_const_struct_std_pair_const_int__int_ptr__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ptrref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<*mut i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut *mut i32 ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int_ptr__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, *mut i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let args = (args.as_ptr() as *const (i32, *mut i32) ); return __cpp2rust_new_node_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, *mut i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let args = (args.as_ptr() as *mut (i32, *mut i32) ); return __cpp2rust_new_node_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, *mut i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, *mut i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_68 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, *mut i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, *mut i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_54 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, *mut i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, *mut i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_61 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Held)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_41 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); __cpp2rust_delete_34 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); if ( { let _a: *const CxxAllocator<(i32, Held)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Held)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = & position ; temporary!(__tmp_17 = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_86 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_17 ) , ) } ) } { 'for_body: { { temporary!(__tmp_18: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_18 = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std_pair_const_int__struct_Held_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Held) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Held__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Held__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); { return { temporary!(__tmp_19: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_19, std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_19 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__Held__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_const_struct_std_pair_const_int__struct_Held__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__Held__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__Held__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int__ref_arr2arr_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2 : *const [ i32 ; 2] , args_3: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_3 = (args_3.as_ptr() as *mut i32 ); return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , args_2 , RvalueRef ::bind ( args_3 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_intarr2arr_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2 : *mut [ i32 ; 2] , args_3: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_3 = (args_3.as_ptr() as *mut i32 ); return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , args_2 , RvalueRef ::bind ( args_3 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *const i32 ); return ( { let _args_2: *const i32  = args_1 ; let _args_3: *const i32  = args_2 ; __cpp2rust_new_node_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( _args_2 ) , LvalueRef ::bind ( _args_3 ) , ) } ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_Held__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Held) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args = (args.as_ptr() as *const (i32, Held) ); return __cpp2rust_new_node_25 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_Held_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Held) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Held__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let args = (args.as_ptr() as *mut (i32, Held) ); return __cpp2rust_new_node_26 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, Held)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Held)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_69 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, Held)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Held)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_55 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, Held)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Held)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_62 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(
        i32,
        (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
    )>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); __cpp2rust_delete_35 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); if ( { let _a: *const CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_49 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_20: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = & position ; temporary!(__tmp_20 = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_87 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_20 ) , ) } ) } { 'for_body: { { temporary!(__tmp_21: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_21 = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__new_75_struct_std_pair_const_int__struct_std_pair_class_std_unique_ptr_struct_Noncopy___int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); { return { temporary!(__tmp_22: (std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_22, std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_22 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ ) , ) ;
link = left ;
} } unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_3: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_3 = (args_3.as_ptr() as *mut i32 ); return __cpp2rust_new_node_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_std_pair_class_std_unique_ptr_struct_Noncopy___int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let args = (args.as_ptr() as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ); return __cpp2rust_new_node_27 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_56 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32))>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_63 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_43 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); __cpp2rust_delete_36 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); if ( { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_50 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_23: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = & position ; temporary!(__tmp_23 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_88 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_23 ) , ) } ) } { 'for_body: { { temporary!(__tmp_24: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_24 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_73 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_77 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); { return { temporary!(__tmp_25: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_25, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_25 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_const_char__ref_arr9arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2 : *const [ libc::c_char ; 9] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_15 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , args_2 , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>) ); return __cpp2rust_new_node_28 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>) ); return __cpp2rust_new_node_29 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_70 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_57 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_64 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Item__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Item__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_> for std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ { unsafe fn upcast(__p: *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ) } }
impl Downcast<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___> for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ) -> *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___  { (derived_ptr!(__p, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___, __base) as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ ) } }
impl std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Item> {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_26: (std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_26, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_26 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_27: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( { temporary!(__tmp_27 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_27 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_28: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( { temporary!(__tmp_28 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_28 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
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
    pub unsafe fn try_emplace_8_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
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
        __return .write ( { temporary!(__tmp_30: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_30 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_30 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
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
        __return .write ( { temporary!(__tmp_31: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_31 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_31 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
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
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__unsigned_int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__unsigned_int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_> for std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { unsafe fn upcast(__p: *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ) } }
impl Downcast<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___> for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ ) -> *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___  { (derived_ptr!(__p, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___, __base) as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ ) } }
impl std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_unsigned_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u32);
        std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::__try_emplace_12_const_int_ref_unsigned_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_unsigned_char_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u8);
        std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::__try_emplace_12_const_int_ref_unsigned_char_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_unsigned_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_33: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = ( { temporary!(__tmp_33 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_33 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_unsigned_char_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut u8);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_34: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  = ( { temporary!(__tmp_34 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_char_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_34 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int_ptr__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int_ptr__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_> for std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ { unsafe fn upcast(__p: *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ) } }
impl Downcast<std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___> for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ ) -> *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___  { (derived_ptr!(__p, std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___, __base) as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ ) } }
impl std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ptrref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut *mut i32);
        std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::__try_emplace_12_const_int_ref_int_ptrref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ptrref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<*mut i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ );
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_35: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  = ( { temporary!(__tmp_35 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ptrref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_35 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__Held__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__Held__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_> for std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ { unsafe fn upcast(__p: *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ) } }
impl Downcast<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___> for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ ) -> *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___  { (derived_ptr!(__p, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___, __base) as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ ) } }
impl std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Held> {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_36: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_36, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_36 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_const_int__ref_arr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *const [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_const_int__ref_arr2arr_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , args_1 , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_intarr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *mut [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_intarr2arr_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , args_1 , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *const i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_37: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( { temporary!(__tmp_37 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_37 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_38: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( { temporary!(__tmp_38 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_38 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_39: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( { temporary!(__tmp_39 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_39 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_const_int__ref_arr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *const [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_40: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( { temporary!(__tmp_40 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int__ref_arr2arr_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_40 ) , LvalueRef ::bind ( key ) , args_1 , RvalueRef ::bind ( args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_intarr2arr_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: *mut [i32; 2],
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_41: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( { temporary!(__tmp_41 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_intarr2arr_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_41 ) , LvalueRef ::bind ( key ) , args_1 , RvalueRef ::bind ( args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_42: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Held__  = ( { temporary!(__tmp_42 = <std___cpp2rust_mapped >::default() ); let _args_1: *const i32  = key ; let _args_2: *const i32  = args ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_42 ) , LvalueRef ::bind ( _args_1 ) , LvalueRef ::bind ( _args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_pair_std_unique_ptr_Noncopy___int___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_pair_std_unique_ptr_Noncopy___int___value_compare {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_> for std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { unsafe fn upcast(__p: *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ) } }
impl Downcast<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____> for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ ) -> *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____  { (derived_ptr!(__p, std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____, __base) as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ) } }
impl std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) , key: LvalueRef<Const<i32 >>, args_1: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_2: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let key = (key.as_ptr() as *const i32 ); let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_2 = (args_2.as_ptr() as *mut i32 ); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::__try_emplace_12_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) , key: LvalueRef<Const<i32 >>, args_1: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_2: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ ); let key = (key.as_ptr() as *const i32 ); let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__ ); let args_2 = (args_2.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_43: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  = ( { temporary!(__tmp_43 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_43 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_basic_string_char___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_> for std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { unsafe fn upcast(__p: *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ) } }
impl Downcast<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ ) -> *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____  { (derived_ptr!(__p, std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____, __base) as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ) } }
impl std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8_const_char__ref_arr9arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args : *const [ libc::c_char ; 9] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::__try_emplace_12_const_int_ref_const_char__ref_arr9arr ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , args , ) ;
return ;
;
} pub unsafe fn try_emplace_8_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::__try_emplace_12_const_int_ref_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_int_ref_const_char__ref_arr9arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args : *const [ libc::c_char ; 9] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_44: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = ( { temporary!(__tmp_44 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_const_char__ref_arr9arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_44 ) , LvalueRef ::bind ( key ) , args , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} unsafe fn __try_emplace_12_const_int_ref_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_, bool) , key: LvalueRef<Const<i32 >>, args: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ ); let key = (key.as_ptr() as *const i32 ); let args = (args.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_45: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  = ( { temporary!(__tmp_45 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_45 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Temporary_ {
    __empty: u8,
}
impl std_default_delete_Temporary_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Temporary) {
        let this = (this.as_ptr() as *const std_default_delete_Temporary_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Temporary>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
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
pub struct std_default_delete_Nested_ {
    __empty: u8,
}
impl std_default_delete_Nested_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Nested) {
        let this = (this.as_ptr() as *const std_default_delete_Nested_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Nested>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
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
pub struct std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    __empty: u8,
}
impl std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
    ) {
        let this = (this.as_ptr()
            as *const std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_unique_ptr_Temporary__std_default_delete_Temporary__>())
                > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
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
pub struct std_default_delete_Noncopy_ {
    __empty: u8,
}
impl std_default_delete_Noncopy_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Noncopy) {
        let this = (this.as_ptr() as *const std_default_delete_Noncopy_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Noncopy>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Temporary,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub pointer_: *mut Temporary,
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Temporary) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Temporary) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let mut deleter: std_default_delete_Temporary_ = <std_default_delete_Temporary_>::default();
        std_default_delete_Temporary_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Temporary) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let mut old: *mut Temporary = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Temporary_ptr_struct_std_default_delete_struct_Temporary__1(
        this: LvalueRef<Self>,
        mut p: *mut Temporary,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_);
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub pointer_: *mut Nested,
}
impl std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Nested) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Nested) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_);
        let mut deleter: std_default_delete_Nested_ = <std_default_delete_Nested_>::default();
        std_default_delete_Nested_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_
{
    pub pointer_: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ ); let mut deleter : std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ = <std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ >::default() ;
;
;
std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Noncopy,
        _a1: LvalueRef<std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub pointer_: *mut Noncopy,
}
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Noncopy) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Noncopy) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_);
        let mut deleter: std_default_delete_Noncopy_ = <std_default_delete_Noncopy_>::default();
        std_default_delete_Noncopy_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Temporary) {
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    data_: std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_,
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Temporary> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Temporary {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut Temporary {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Temporary__std_default_delete_Temporary__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Temporary {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        let mut p: *mut Temporary = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Temporary = (*this).data_.pointer_;
                std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
        ({
            let _p: *mut Temporary =
                std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                    &raw mut (*other),
                ));
            let _arg1: *mut std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__assign_8_struct_Temporary_ptr_struct_std_default_delete_struct_Temporary__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Nested) {
        std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Nested__std_default_delete_Nested__ {
    data_: std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_,
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Nested {
        let this = (this.as_ptr() as *const std_unique_ptr_Nested__std_default_delete_Nested__);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Nested__std_default_delete_Nested__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Nested__std_default_delete_Nested__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Nested = (*this).data_.pointer_;
                std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ , ) { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { data_ : std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ , }
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__ > { let this = (this.as_ptr() as *const std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ ); return LvalueRef ::bind ( & mut ( * ( * this ) . data_ . pointer_ ) ) ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Noncopy) {
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    data_: std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_,
}
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Noncopy__std_default_delete_Noncopy__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Noncopy {
        let this = (this.as_ptr() as *const std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Noncopy {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        let mut p: *mut Noncopy = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Noncopy = (*this).data_.pointer_;
                std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_89(
    __return: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__,
) {
    std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_3_1(__return, {
        let __p: *mut Temporary = Box::leak(Box::new(<Temporary>::zero_init()));
        Temporary::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_90(__return: *mut std_unique_ptr_Nested__std_default_delete_Nested__) {
    std_unique_ptr_Nested__std_default_delete_Nested__::constructor_3_1(__return, {
        let __p: *mut Nested = Box::leak(Box::new(<Nested>::zero_init()));
        Nested::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_91(
    __return: *mut std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____,
    args: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
) {
    let args = (args.as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__);
    std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::constructor_3_1(__return, { let __p: *mut std_unique_ptr_Temporary__std_default_delete_Temporary__  = Box::leak(Box::new(<std_unique_ptr_Temporary__std_default_delete_Temporary__ >::zero_init())); std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(__p, RvalueRef::bind(args )) ;
__p } ) ;
    return;
}
pub unsafe fn make_unique_92(__return: *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__) {
    std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_3_1(
        __return,
        (Box::leak(Box::<Noncopy>::new(<Noncopy>::default())) as *mut Noncopy),
    );
    return;
}
pub static mut made_93: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut visits_94: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_95(
    m: LvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
) -> LvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___> {
    let m = (m.as_ptr()
        as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)).prefix_inc();
    return LvalueRef::bind(m);
}
pub unsafe fn place_96(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = (n.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)).prefix_inc();
    return LvalueRef::bind(n);
}
pub static mut temporary_calls_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_97)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Nested {
    pub inner: Temporary,
}
impl Nested {
    pub unsafe fn constructor_1(this: *mut Self) {
        Temporary::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_temporary_98() -> Temporary {
    return {
        let mut __v: Temporary = ZeroInitialization::zero_init();
        Temporary::constructor_1(&raw mut __v);
        __v
    };
}
pub unsafe fn make_nested_99() -> Nested {
    return {
        let mut __v: Nested = ZeroInitialization::zero_init();
        Nested::constructor_1(&raw mut __v);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub ptr: std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_unique_89(&raw mut (*this).ptr);
    }
    pub unsafe fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *mut Owner);
        return LvalueRef::bind(
            &(*std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                LvalueRef::bind(&raw const (*this).ptr),
            ))
            .n,
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(
            &raw mut (*this).ptr,
            RvalueRef::bind(&mut (*_a0).ptr),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Noncopy {
    pub n: i32,
}
impl Noncopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        unsafe { Noncopy { n: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Held {
    pub ptr: *const i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, n: LvalueRef<Const<i32>>) {
        let n = (n.as_ptr() as *const i32);
        (&raw mut (*this).ptr).write((n));
    }
    pub unsafe fn constructor_3(this: *mut Self, n: *const [i32; 2], mut _a1: i32) {
        (&raw mut (*this).ptr).write((*n).as_ptr());
    }
}
impl Default for Held {
    fn default() -> Self {
        unsafe {
            Held {
                ptr: std::ptr::null(),
            }
        }
    }
}
pub static mut global_values_100: std::cell::LazyCell<
    Box<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        > = {
            let mut __v: Box<
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
            > = Box::new(ZeroInitialization::zero_init());
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(&raw mut *__v) ;
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_values_100),
            ))
        });
        __static
    }
});
pub static mut global_key_101: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_103: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_104: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_105: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_106: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_107: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_46: Temporary = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_values_100)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_101)) ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_46 = make_temporary_98 ( ) ) ) ) . n ) , ) ;
            __v
        }
    }
});
pub static mut global_conditional_108: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ) = ZeroInitialization::zero_init();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_values_100)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_102)) ) , LvalueRef ::bind ( if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_106)) { ( & mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_104)) .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_105)) .prefix_inc() ) as *mut i32 ) } ) , ) ;
        __v
    }
});
pub static mut global_owned_109: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        temporary!(__tmp_47: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_values_100)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_103)) ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_47, make_unique_89 ( &raw mut __tmp_47 , ) ) ) ) ) , ) ) . n ) , ) ;
            __v
        }
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_107)).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut global_temporary_107
                    ))
                    .0
                ),
            ))
            .1) == (5)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_109)).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_109)).0
                ),
            ))
            .1) == (5)))
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_108)).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut global_conditional_108
                    ))
                    .0
                ),
            ))
            .1) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_104)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_105)) == (1)))
    );
    object!(
        m,
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1(
        )
    );
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_48 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut counter ) , RvalueRef ::bind ( & mut __tmp_48 ) , )
            });
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) = 0;
    object!(
        hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |hit| {
            temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
            ({
                let __object = &raw mut ( * ((receiver_95 ( LvalueRef ::bind ( & mut m ) , ) ).as_ptr() as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ ) ) ;
                temporary!(__tmp_49 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(__object) , hit , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * ( * ((place_96 ( LvalueRef ::bind ( & mut counter ) , ) ).as_ptr() as *mut i32 ) ) .prefix_inc() ) ) , RvalueRef ::bind ( & mut __tmp_49 ) , )
            })
        }
    );
    assert!(
        (((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)) == (2))
            && (!((hit).1)))
    );
    key.prefix_inc();
    object!(
        inserted,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |inserted| {
            temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_50 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , inserted , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * counter .prefix_inc() ) ) , RvalueRef ::bind ( & mut __tmp_50 ) , )
            })
        }
    );
    assert!(
        (((counter) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (1))
            && ((inserted).1))
    );
    object!(
        assigned,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |assigned| {
            temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_51 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , assigned , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 9  }, (& mut counter  as *mut i32)) { (__tmp_53, __tmp_52) => { __tmp_52.write(__tmp_53); __tmp_52 } } ) , RvalueRef ::bind ( & mut __tmp_51 ) , )
            })
        }
    );
    assert!(
        (((counter) == (9))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (1))
            && (!((assigned).1)))
    );
    key.prefix_inc();
    object!(
        compound,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |compound| {
            temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_54 = 2);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , compound , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 4  }, (& mut counter  as *mut i32)) { (__tmp_56, __tmp_55) => { __tmp_55.write((*__tmp_55) + __tmp_56 ); __tmp_55 } } ) , RvalueRef ::bind ( & mut __tmp_54 ) , )
            })
        }
    );
    assert!(
        (((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (2))
            && ((compound).1))
    );
    assert!(
        ((((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
            LvalueRef::bind(&raw const (inserted).0),
        ))
        .1
        .value)
            == (7))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                LvalueRef::bind(&raw const (compound).0),
            ))
            .1
            .value) == (15)))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_57 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * array [ ( index .postfix_inc() ) as usize ] .prefix_inc() ) ) , RvalueRef ::bind ( & mut __tmp_57 ) , )
            });
        }
    };
    assert!(
        (((index) == (1))
            && ((array[(0) as usize]) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_58: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_58 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 5  }, (& mut array [ ( index .postfix_inc() ) as usize ]  as *mut i32)) { (__tmp_60, __tmp_59) => { __tmp_59.write(__tmp_60); __tmp_59 } } ) , RvalueRef ::bind ( & mut __tmp_58 ) , )
            });
        }
    };
    assert!(
        (((index) == (2))
            && ((array[(1) as usize]) == (8))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (4)))
    );
    {
        temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_61 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ ( ( counter ) + ( 1 ) )  }, (& mut counter  as *mut i32)) { (__tmp_63, __tmp_62) => { __tmp_62.write(__tmp_63); __tmp_62 } } ) , RvalueRef ::bind ( & mut __tmp_61 ) , )
            });
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_64: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_64 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( if choose { ( & mut ( * a .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * b .prefix_inc() ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_64 ) , )
            });
        }
    };
    assert!(
        (((a) == (0))
            && ((b) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_65 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( if choose { ( & mut ( * a .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * b .prefix_inc() ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_65 ) , )
            });
        }
    };
    assert!(
        (((a) == (1))
            && ((b) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (4)))
    );
    {
        temporary!(__tmp_66: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_66 = 3);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * ({ counter .postfix_inc() ; & mut counter  }) ) ) , RvalueRef ::bind ( & mut __tmp_66 ) , )
            });
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_93)) == (4)))
    );
    object!(unsigned_map, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_1());
    let mut n: u32 = !0_u32;
    object!(
        wrapped,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool
        )),
        |wrapped| {
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::try_emplace_8_unsigned_int_ref ( LvalueRef::bind(&raw mut unsigned_map ) , wrapped , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 1_u32  }, (& mut n  as *mut u32)) { (__tmp_68, __tmp_67) => { __tmp_67.write((*__tmp_67) . wrapping_add ( __tmp_68 ) ); __tmp_67 } } ) , )
        }
    );
    assert!((( ( ( n ) == ( 0_u32 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (wrapped ).0 ) , ) ) ).1 ) == ( 0_u32 ) ) ) ));
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    object!(
        narrowed,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
            bool
        )),
        |narrowed| {
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::try_emplace_8_unsigned_char_ref ( LvalueRef::bind(&raw mut unsigned_map ) , narrowed , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 2  }, (& mut bytes [ ( index .postfix_inc() ) as usize ]  as *mut u8)) { (__tmp_70, __tmp_69) => { __tmp_69.write(( ( (*__tmp_69) as i32 ) + __tmp_70 ) as u8 ); __tmp_69 } } ) , )
        }
    );
    assert!((( ( ( index ) == ( 1 ) ) ) && ( ( ( ( bytes [ ( 0 ) as usize ] as i32 ) ) == ( 1 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (narrowed ).0 ) , ) ) ).1 ) == ( 1_u32 ) ) ) ));
    object!(
        changed,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    (*((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::operator_index_3(
        LvalueRef::bind(&raw mut changed),
        LvalueRef::bind(&key),
    ))
    .as_ptr() as *mut i32)) = 10;
    let mut effects: i32 = 0;
    object!(
        erased,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |erased| ({
            let _key: *const i32 = &key;
            let _args: *mut i32 = &mut (*({
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_48 ( LvalueRef::bind(&raw mut changed . __base ) , LvalueRef ::bind ( & key ) , ) ;
                {
                    let __tmp_71 = &mut effects;
                    (*__tmp_71).prefix_inc();
                    __tmp_71
                }
            }));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut changed ) , erased , LvalueRef ::bind ( _key ) , LvalueRef ::bind ( _args ) , )
        })
    );
    assert!(
        (((effects) == (1))
            && ((erased).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const (erased).0),
            ))
            .1) == (1)))
    );
    object!(
        updated,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |updated| ({
            let _key: *const i32 = &key;
            let _args: *mut i32 = &mut (*({
                ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut changed ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut i32 ) ) .prefix_inc() ;
                {
                    let __tmp_72 = &mut effects;
                    (*__tmp_72).prefix_inc();
                    __tmp_72
                }
            }));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut changed ) , updated , LvalueRef ::bind ( _key ) , LvalueRef ::bind ( _args ) , )
        })
    );
    assert!(
        (((effects) == (2))
            && (!((updated).1))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const (updated).0),
            ))
            .1) == (2)))
    );
    object!(pointers, std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::constructor_1());
    let mut p: *mut i32 = array.as_mut_ptr();
    object!(
        pointer,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
            bool
        )),
        |pointer| {
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::try_emplace_8_int_ptrref ( LvalueRef::bind(&raw mut pointers ) , pointer , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( match ({ 1  }, (& mut p  as *mut *mut i32)) { (__tmp_74, __tmp_73) => { __tmp_73.write(((*__tmp_73)).offset((__tmp_74 as isize))); __tmp_73 } } ) , )
        }
    );
    assert!((( ( ( p ) == ( array .as_mut_ptr() . offset ( ( 1 ) as isize ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_arrow ( LvalueRef::bind(&raw const (pointer ).0 ) , ) ) ).1 ) == ( p ) ) ) ));
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 42 ;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                object!(
                    r0,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r0| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r0 , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , RvalueRef ::bind ( & mut ( * moved .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r1,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r1| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , r1 , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , LvalueRef ::bind ( & mut ( * forwarded .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r2,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r2| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r2 , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , RvalueRef ::bind ( & mut ( * xvalue .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r3,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r3| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , r3 , LvalueRef ::bind ( & keys [ ( 3 ) as usize ] ) , LvalueRef ::bind ( & mut ( * lvalue .prefix_inc() ) ) , )
                    }
                );
                object!(
                    r4,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r4| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r4 , LvalueRef ::bind ( & keys [ ( 4 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (match ({ 5  }, (& mut assigned  as *mut i32)) { (__tmp_76, __tmp_75) => { __tmp_75.write(__tmp_76); __tmp_75 } } ) ) ) , )
                    }
                );
                object!(
                    r5,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |r5| {
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , r5 , LvalueRef ::bind ( & keys [ ( 5 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (match ({ 1  }, (& mut nested  as *mut i32)) { (__tmp_78, __tmp_77) => { __tmp_77.write((*__tmp_77) + __tmp_78 ); __tmp_77 } } ) ) ) , )
                    }
                );
                assert!(
                    (((moved) == (1))
                        && ((forwarded) == (1))
                        && ((xvalue) == (1))
                        && ((lvalue) == (1))
                        && ((assigned) == (5))
                        && ((nested) == (1)))
                );
                assert!(
                    (((((r0).1) as i32) == (!(hit != 0) as i32))
                        && ((((r1).1) as i32) == (!(hit != 0) as i32))
                        && ((((r2).1) as i32) == (!(hit != 0) as i32))
                        && ((((r3).1) as i32) == (!(hit != 0) as i32))
                        && ((((r4).1) as i32) == (!(hit != 0) as i32))
                        && ((((r5).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!((( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) ) == ( ( if ( hit != 0 ) { 42 } else { if ( ( k ) == ( 4 ) ) { 5 } else { 1 } } ) ) ) ));
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(selected, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1());
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                {
                                    let mut __begin4: *const i32 = keys.as_ptr();
                                    let mut __end4: *const i32 =
                                        keys.as_ptr().offset((3_i64) as isize);
                                    'loop_: for _ in Iterator::new(
                                        (&mut __begin4).bind_lvalue(),
                                        (&mut __end4).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = (*__begin4);
                                        ( * ((std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: operator_index_3 ( LvalueRef::bind(&raw mut selected ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut Item ) ) . value = 42 ;
                                    }
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            object!(
                                prefix,
                                ((
                                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                                    bool
                                )),
                                |prefix| {
                                    temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(__tmp_79 = 2);
                                        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut selected ) , prefix , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( * a .prefix_inc() ) as *mut i32 ) } else { ( & mut ( * b .prefix_inc() ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_79 ) , )
                                    })
                                }
                            );
                            object!(
                                assignment,
                                ((
                                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                                    bool
                                )),
                                |assignment| {
                                    temporary!(__tmp_80: i32 = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(__tmp_80 = 2);
                                        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut selected ) , assignment , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( ( * (match ({ 5  }, (& mut c  as *mut i32)) { (__tmp_82, __tmp_81) => { __tmp_81.write(__tmp_82); __tmp_81 } } ) ) ) as *mut i32 ) } else { ( & mut ( ( * (match ({ 6  }, (& mut d  as *mut i32)) { (__tmp_84, __tmp_83) => { __tmp_83.write(__tmp_84); __tmp_83 } } ) ) ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_80 ) , )
                                    })
                                }
                            );
                            object!(
                                compound,
                                ((
                                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                                    bool
                                )),
                                |compound| {
                                    temporary!(__tmp_85: i32 = ZeroInitialization::zero_init());
                                    ({
                                        temporary!(__tmp_85 = 2);
                                        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut selected ) , compound , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( ( * (match ({ 1  }, (& mut e  as *mut i32)) { (__tmp_87, __tmp_86) => { __tmp_86.write((*__tmp_86) + __tmp_87 ); __tmp_86 } } ) ) ) as *mut i32 ) } else { ( & mut ( ( * (match ({ 2  }, (& mut f  as *mut i32)) { (__tmp_89, __tmp_88) => { __tmp_88.write((*__tmp_88) + __tmp_89 ); __tmp_88 } } ) ) ) as *mut i32 ) } ) , RvalueRef ::bind ( & mut __tmp_85 ) , )
                                    })
                                }
                            );
                            assert!(
                                (((a)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((b)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 1 } else { 3 })
                                        })))
                            );
                            assert!(
                                (((c)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 5 } else { 7 })
                                    } else {
                                        0
                                    }))
                                    && ((d)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 6 } else { 8 })
                                        })))
                            );
                            assert!(
                                (((e)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((f)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 2 } else { 4 })
                                        })))
                            );
                            assert!(
                                (((((prefix).1) as i32) == (!(hit != 0) as i32))
                                    && ((((assignment).1) as i32) == (!(hit != 0) as i32))
                                    && ((((compound).1) as i32) == (!(hit != 0) as i32)))
                            );
                            assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(&raw const (prefix ).0 ) , ) ) ).1 . value ) == ( ( if ( hit != 0 ) { 42 } else { 3 } ) ) ) ));
                            assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(&raw const (assignment ).0 ) , ) ) ).1 . value ) == ( ( if ( hit != 0 ) { 42 } else { if ( choose != 0 ) { 7 } else { 8 } } ) ) ) ));
                            assert!((( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(&raw const (compound ).0 ) , ) ) ).1 . value ) == ( ( if ( hit != 0 ) { 42 } else { if ( choose != 0 ) { 3 } else { 4 } } ) ) ) ));
                        }
                        choose.prefix_inc();
                    }
                }
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((3_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 42 ;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_97));
                let mut index: i32 = 0;
                object!(
                    member,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |member| {
                        temporary!(__tmp_90: Temporary = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , member , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_90 = make_temporary_98 ( ) ) ) ) . n ) , )
                    }
                );
                object!(
                    nested,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |nested| {
                        temporary!(__tmp_91: Nested = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , nested , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_91 = make_nested_99 ( ) ) ) ) . inner . n ) , )
                    }
                );
                object!(
                    element,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |element| {
                        temporary!(__tmp_92: Temporary = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut values ) , element , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , RvalueRef ::bind ( & mut ( * (temporary!(__tmp_92 = make_temporary_98 ( ) ) ) ) . data [ ( index .postfix_inc() ) as usize ] ) , )
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_97))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((member).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                );
                assert!((( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (member ).0 ) , ) ) ).1 ) == ( ( if ( hit != 0 ) { 42 } else { 5 } ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (nested ).0 ) , ) ) ).1 ) == ( ( if ( hit != 0 ) { 42 } else { 5 } ) ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (element ).0 ) , ) ) ).1 ) == ( ( if ( hit != 0 ) { 42 } else { 6 } ) ) ) ) ));
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                    std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ordinary ) , ) ;
                                };
                            }
                            before = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut temporary_calls_97,
                            ));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_93: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut ( * if ( choose != 0 ) { (& mut make_nested_99 ( ) . inner . n  as *mut i32 ) } else { (& mut ( * (temporary!(__tmp_93 = make_temporary_98 ( ) ) ) ) . data [ ( index .postfix_inc() ) as usize ]  as *mut i32 ) } ) ) , ) ;
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut references ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr )
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_97
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(arrays, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_94: i32 = ZeroInitialization::zero_init());
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        ({
                                            temporary!(__tmp_94 = 0);
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_const_int__ref_arr2arr_int ( LvalueRef::bind(&raw mut arrays ) , &raw mut __v , LvalueRef ::bind ( & key ) , & ordinary_array , RvalueRef ::bind ( & mut __tmp_94 ) , )
                                        });
                                    }
                                };
                            }
                            before = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut temporary_calls_97,
                            ));
                            {
                                temporary!(__tmp_95: i32 = ZeroInitialization::zero_init());
                                temporary!(__tmp_96: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        ({
                                            temporary!(__tmp_95 = 0);
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_intarr2arr_int ( LvalueRef::bind(&raw mut arrays ) , &raw mut __v , LvalueRef ::bind ( & key ) , & mut ( * if ( choose != 0 ) { (& mut make_nested_99 ( ) . inner . data  as *mut [ i32 ; 2] ) } else { (& mut (*temporary!(__tmp_96 = make_temporary_98 ( ) ) ) . data  as *mut [ i32 ; 2] ) } ) , RvalueRef ::bind ( & mut __tmp_95 ) , )
                                        });
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut arrays ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr . offset ( ( 1 ) as isize ) )
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_97
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = 42 ;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_97));
                let mut index: i32 = 0;
                object!(
                    arrow,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |arrow| {
                        temporary!(__tmp_97: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , arrow , LvalueRef ::bind ( & keys [ ( 0 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_97, make_unique_89 ( &raw mut __tmp_97 , ) ) ) ) ) , ) ) . n ) , )
                    }
                );
                object!(
                    nested,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |nested| {
                        temporary!(__tmp_98: std_unique_ptr_Nested__std_default_delete_Nested__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , nested , LvalueRef ::bind ( & keys [ ( 1 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Nested__std_default_delete_Nested__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_98, make_unique_90 ( &raw mut __tmp_98 , ) ) ) ) ) , ) ) . inner . n ) , )
                    }
                );
                object!(
                    element,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |element| {
                        temporary!(__tmp_99: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , element , LvalueRef ::bind ( & keys [ ( 2 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_99, make_unique_89 ( &raw mut __tmp_99 , ) ) ) ) ) , ) ) . data [ ( index .postfix_inc() ) as usize ] ) , )
                    }
                );
                object!(
                    get,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |get| {
                        temporary!(__tmp_100: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , get , LvalueRef ::bind ( & keys [ ( 3 ) as usize ] ) , LvalueRef ::bind ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__::get ( LvalueRef::bind(& ( * (temporary!(__tmp_100, make_unique_89 ( &raw mut __tmp_100 , ) ) ) ) ) , ) ) . n ) , )
                    }
                );
                object!(
                    deref,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |deref| {
                        temporary!(__tmp_101: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , deref , LvalueRef ::bind ( & keys [ ( 4 ) as usize ] ) , LvalueRef ::bind ( & mut ( ( * ((std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_101, make_unique_89 ( &raw mut __tmp_101 , ) ) ) ) ) , ) ).as_ptr() as *mut Temporary ) ) ) . n ) , )
                    }
                );
                object!(
                    indirect,
                    ((
                        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
                        bool
                    )),
                    |indirect| {
                        temporary!(__tmp_103: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                        temporary!(__tmp_102: std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ = ZeroInitialization::zero_init());
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut values ) , indirect , LvalueRef ::bind ( & keys [ ( 5 ) as usize ] ) , LvalueRef ::bind ( & mut ( ( * ((std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_102, ( { temporary!(__tmp_103, make_unique_89 ( &raw mut __tmp_103 , ) ); make_unique_91 ( &raw mut __tmp_102 , RvalueRef ::bind ( & mut __tmp_103 ) , ) } ) ) ) ) ) , ) ).as_ptr() as *mut std_unique_ptr_Temporary__std_default_delete_Temporary__ ) ) ) , ) ).as_ptr() as *mut Temporary ) ) ) . n ) , )
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_97))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((arrow).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32))
                        && ((((element).1) as i32) == (!(hit != 0) as i32))
                        && ((((get).1) as i32) == (!(hit != 0) as i32))
                        && ((((deref).1) as i32) == (!(hit != 0) as i32))
                        && ((((indirect).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!((( ( ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut values ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) ) == ( ( if ( hit != 0 ) { 42 } else { if ( ( k ) == ( 2 ) ) { 6 } else { 5 } } ) ) ) ));
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                    std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ordinary ) , ) ;
                                };
                            }
                            before = (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut temporary_calls_97,
                            ));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_104: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                                temporary!(__tmp_105: std_unique_ptr_Temporary__std_default_delete_Temporary__ = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut references ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( if ( choose != 0 ) { ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_104, make_unique_89 ( &raw mut __tmp_104 , ) ) ) ) ) , ) ) . n as *mut i32 ) } else { ( & mut ( * std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_105, make_unique_89 ( &raw mut __tmp_105 , ) ) ) ) ) , ) ) . data [ ( index .postfix_inc() ) as usize ] as *mut i32 ) } ) , ) ;
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut references ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr )
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_97
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(owners, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            {
                                temporary!(__tmp_106: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_, bool)  = ZeroInitialization::zero_init();
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_const_int_ref ( LvalueRef::bind(&raw mut owners ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( ((Owner::value ( LvalueRef::bind(&mut ( * (temporary!(__tmp_106, Owner::constructor_1(&raw mut __tmp_106) ) ) ) ) , ) ).as_ptr() as *const i32 ) ) , ) ;
                                    };
                                    value = ( * ( * ((std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(&raw mut owners ) , LvalueRef ::bind ( & key ) , ) ).as_ptr() as *mut Held ) ) . ptr )
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    object!(move_only, std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_1());
    object!(move_new, ((std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) ), |move_new| { temporary!(__tmp_107: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ = ZeroInitialization::zero_init());temporary!(__tmp_108: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_107, make_unique_92 ( &raw mut __tmp_107 , ) ); temporary!(__tmp_108 = 7 ); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(&raw mut move_only ) , move_new , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_107 ) , RvalueRef ::bind ( & mut __tmp_108 ) , ) } )  });
    object!(move_hit, ((std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_, bool) ), |move_hit| { temporary!(__tmp_109: std_unique_ptr_Noncopy__std_default_delete_Noncopy__ = ZeroInitialization::zero_init());temporary!(__tmp_110: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_109, make_unique_92 ( &raw mut __tmp_109 , ) ); temporary!(__tmp_110 = 9 ); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(&raw mut move_only ) , move_hit , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_109 ) , RvalueRef ::bind ( & mut __tmp_110 ) , ) } )  });
    assert!((((move_new).1) && (!((move_hit).1))));
    assert!((( ( ( ( * std_unique_ptr_Noncopy__std_default_delete_Noncopy__ :: operator_arrow ( LvalueRef::bind(&raw const ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_arrow ( LvalueRef::bind(&raw const (move_new ).0 ) , ) ) ).1 ).0 ) , ) ) . n ) == ( 5 ) ) ) && ( ( ( ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_arrow ( LvalueRef::bind(&raw const (move_hit ).0 ) , ) ) ).1 ).1 ) == ( 7 ) ) ) ));
    object!(strings, std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"value".as_ptr()),
        (0..)
            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            bool,
        ) = ZeroInitialization::zero_init();
        std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_8_const_char__ref_arr9arr ( LvalueRef::bind(&raw mut strings ) , &raw mut __v , LvalueRef ::bind ( & key ) , & std::mem::transmute(*b"original\0") , ) ;
    };
    object!(
        string_hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            bool
        )),
        |string_hit| {
            std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_8_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut strings ) , string_hit , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut ( * ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)) .prefix_inc() ; & mut text  }) ) ) , )
        }
    );
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)) == (3))
            && (!((string_hit).1))
            && ((text) == {
                std::slice::from_raw_parts(
                    (c"value".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    key.prefix_inc();
    object!(
        string_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
            bool
        )),
        |string_new| {
            std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_8_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut strings ) , string_new , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut ( * ({ (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)) .prefix_inc() ; & mut text  }) ) ) , )
        }
    );
    assert!((( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_94)) ) == ( 4 ) ) ) && ( (string_new ).1 ) && ( ((( * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(&raw const (string_new ).0 ) , ) ) ).1 ) == { std::slice::from_raw_parts((c"value" .as_ptr() ), (0..).take_while(|&i| *(c"value" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ));
    return 0;
}
pub unsafe fn pair_construct_71(
    __return: *mut (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32),
    first: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    second: RvalueRef<i32>,
) {
    let first = (first.as_ptr() as *mut std_unique_ptr_Noncopy__std_default_delete_Noncopy__);
    let second = (second.as_ptr() as *mut i32);
    {
        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
            &raw mut (*__return).0,
            RvalueRef::bind(first),
        );
        (&raw mut (*__return).1).write((*second));
    };
    return;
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type IndirectionResult = LvalueRef<(i32, Item)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Item)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Item))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(i32, u32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, u32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type IndirectionResult = LvalueRef<(i32, *mut i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, *mut i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, *mut i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type IndirectionResult = LvalueRef<(i32, Held)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Held)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, Held))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type IndirectionResult = LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, (std_unique_ptr_Noncopy__std_default_delete_Noncopy__, i32)) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(i32, Vec<libc::c_char>)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let a = (a.as_ptr() as *const Self);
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
        let a = (a.as_ptr() as *mut Self);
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
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Held {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Held {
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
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
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::copy_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Nested__std_default_delete_Nested__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Nested__std_default_delete_Nested__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Noncopy__std_default_delete_Noncopy__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_93);
    std::cell::LazyCell::force(&*&raw const visits_94);
    std::cell::LazyCell::force(&*&raw const temporary_calls_97);
    std::cell::LazyCell::force(&*&raw const global_values_100);
    std::cell::LazyCell::force(&*&raw const global_key_101);
    std::cell::LazyCell::force(&*&raw const conditional_key_102);
    std::cell::LazyCell::force(&*&raw const owned_key_103);
    std::cell::LazyCell::force(&*&raw const global_a_104);
    std::cell::LazyCell::force(&*&raw const global_b_105);
    std::cell::LazyCell::force(&*&raw const global_choose_106);
    std::cell::LazyCell::force(&*&raw const global_temporary_107);
    std::cell::LazyCell::force(&*&raw const global_conditional_108);
    std::cell::LazyCell::force(&*&raw const global_owned_109);
}
