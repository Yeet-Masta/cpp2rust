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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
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
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_16(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_17(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_18(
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
pub fn __cpp2rust_copied_19(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_20(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_21(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_22(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_23(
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
pub fn __cpp2rust_takes_memory_24(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_25(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_26(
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
pub fn __cpp2rust_move_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_28(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_29(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_30(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_31(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_32(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_33(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_34(
    a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    b: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
pub fn __cpp2rust_swap_allocators_35(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_int_ {}
impl std_greater_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } > { (b.read()) });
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
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_int_ {}
impl std___cpp2rust_key_of_set_int_ {
    pub fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = this.with(|__s| __s.__node_.clone());
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = this.with(|__s| __s.__allocator_.clone());
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        ({
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(taken.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.__node_.clone())).is_null()) {
            ({
                __cpp2rust_delete_14(
                    LvalueRef::bind(this.with(|__s| __s.__allocator_.clone())),
                    this.with(|__s| __s.__node_.clone()),
                )
            });
        }
        {
            let __p = this.with(|__s| __s.__allocator_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_tree_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_16 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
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
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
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
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_int_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_37(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        ({
            __cpp2rust_copied_20(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(( { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            })
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_list_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, end_).write(other.with(|__s| __s.end_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind((other).clone())) });
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.end_.clone()),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = position.__link_.with(|__s| __s.next.clone());
        ({
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                ({
                    std_list_int__std_allocator_int__::__unlink(
                        LvalueRef::bind(this.clone()),
                        (position.__link_).clone(),
                    )
                }),
            )
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_55(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while ({
            operator_ne_38(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_2: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_1: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_1,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __tmp_1.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_2 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_allocator_int__::erase_54(
                                            LvalueRef::bind(this.clone()),
                                            { (*first.borrow()).clone() },
                                        )
                                    })
                                ))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            });
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_15(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_22(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            swap(
                (field_ptr!(this, end_)).bind_lvalue(),
                (field_ptr!(other, end_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(
                ({ std_list_int__std_allocator_int__::begin_19(LvalueRef::bind((other).clone())) }),
            ));
            'loop_: while {
                temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new(
                            ({
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                    (other).clone(),
                                ))
                            })
                        ))
                    );
                    operator_ne_37(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_3.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    ({
                        std_list_int__std_allocator_int__::push_back_45(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__false_::operator_deref(
                                        LvalueRef::bind(position.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                        )
                    });
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.end_.clone()), next).write(this.with(|__s| __s.end_.clone()));
        field!(this.with(|__s| __s.end_.clone()), previous)
            .write(this.with(|__s| __s.end_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        field!(link.with(|__s| __s.previous.clone()), next)
            .write(link.with(|__s| __s.next.clone()));
        field!(link.with(|__s| __s.next.clone()), previous)
            .write(link.with(|__s| __s.previous.clone()));
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        });
    }
    pub fn assign_15_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(
            ({ std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone())) }),
        ));
        'loop_: while {
            temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(
                        ({
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                        })
                    ))
                );
                operator_ne_37(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            }) && ({
                operator_ne_38(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        } {
            let __rhs = (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read());
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(__rhs);
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        if ({
            operator_eq_36(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_list_int__std_allocator_int__::erase_55(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(position.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_5 = Rc::new(RefCell::new(
                                        ({
                                            std_list_int__std_allocator_int__::end_22(
                                                LvalueRef::bind(this.clone()),
                                            )
                                        })
                                    ))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                })
            };
        } else {
            {
                temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(( { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , )
                })
            };
        }
    }
    pub fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({
            operator_ne_38(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            ({
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__true_::operator_deref(
                                        LvalueRef::bind(first.as_pointer()),
                                    )
                                })
                                .const_cast(),
                            ),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_12(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.end_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_30(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            }
            ({
                __cpp2rust_copy_allocator_33(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            ({
                std_list_int__std_allocator_int__::assign_15_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , ( { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            if ({
                __cpp2rust_takes_memory_25(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_28(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                ({
                    std_list_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
        return LvalueRef::bind((this).clone());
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0]);
        };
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
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_tree_node_int_>) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_int_> for std___cpp2rust_tree_link {
    fn downcast(__p: Ptr<std___cpp2rust_tree_link>) -> Ptr<std___cpp2rust_tree_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                std___cpp2rust_tree_node_int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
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
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_tree_next_39(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_40(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_41(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_42(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_41((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_43(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_41((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_44(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_42((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_43((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_43((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_42((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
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
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_39(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_39(this.with(|__s| __s.__link_.clone())) });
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
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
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
pub struct std___cpp2rust_tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_39(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_39(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_int__true_ {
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
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_39(this.with(|__s| __s.__link_.clone())) });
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
        let __rhs = ({ __cpp2rust_tree_next_39(this.with(|__s| __s.__link_.clone())) });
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
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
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
pub fn operator_ne_45(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_46(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_47(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_19 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_45 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_40 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_44 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_9, ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_20 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_10 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_46 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) } { 'for_body: { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_40 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_44 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_11: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_11, ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_11.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) ;
first . prefix_inc () ;
} } fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_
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
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::insert_42_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_12 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { let key : Ptr< i32 > = (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ;
;
;
let mut next : Ptr< std___cpp2rust_tree_link > = (hint . __link_ ).clone() ;
;
;
if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__key ( (next ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} else if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__key ( ( { __cpp2rust_tree_previous_40 ( (next ).clone() , ) } ) , ) } ) ).const_cast() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} let mut left : bool = if ({ (next ).clone() } == { this .with(|__s| __s . header_ .clone())  }) { ( this .with(|__s| __s . size_ ) == 0_usize ) } else { ( next .with(|__s| __s . left .clone()) ).is_null() } ;
;
;
( { __cpp2rust_tree_insert_44 ( this .with(|__s| __s . header_ .clone()) , if left { (next ).clone() } else { ( { __cpp2rust_tree_previous_40 ( (next ).clone() , ) } ) } , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i32>) > , mut last : Ptr< (Value<i32>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_20 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_15 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_46 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) } { 'for_body: { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { let key : Ptr< i32 > = (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ;
;
;
let mut next : Ptr< std___cpp2rust_tree_link > = (hint . __link_ ).clone() ;
;
;
if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (next ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} else if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( ( { __cpp2rust_tree_previous_40 ( (next ).clone() , ) } ) , ) } ) ).const_cast() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} let mut left : bool = if ({ (next ).clone() } == { this .with(|__s| __s . header_ .clone())  }) { ( this .with(|__s| __s . size_ ) == 0_usize ) } else { ( next .with(|__s| __s . left .clone()) ).is_null() } ;
;
;
( { __cpp2rust_tree_insert_44 ( this .with(|__s| __s . header_ .clone()) , if left { (next ).clone() } else { ( { __cpp2rust_tree_previous_40 ( (next ).clone() , ) } ) } , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) ;
first . prefix_inc () ;
} } fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_greater_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_greater_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_greater_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::insert_42_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_16 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_40 ( (parent ).clone() , ) } ) ;
} return if ( { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_44 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_18, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i32>) > , mut last : Ptr< (Value<i32>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_greater_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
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
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_20 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_40 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_44 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_22: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_22, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_22.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_> for std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ {  fn upcast(__p: Ptr< std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ > ) -> Ptr< std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____>(offset_of_field!(std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____, __base))) } }
impl std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_24: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(((*((*temporary!(__tmp_24, ( { std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_24.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_25: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_25 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__std_greater_int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_greater_int_,
}
impl std_map_int__int__std_greater_int___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)>>,
    ) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_26: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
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
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_28: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(((*((*temporary!(__tmp_28, ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_28.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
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
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_29: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_29 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
pub fn swap_48(
    a: LvalueRef<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    b: LvalueRef<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::swap ( LvalueRef::bind(field_ptr!(a , __base) ) , LvalueRef ::bind ( field_ptr!(b , __base) ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_multimap_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_multimap_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_> for std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_ > ) -> Ptr< std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)>>,
    ) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_30: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
}
pub fn swap_49(
    a: LvalueRef<std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    b: LvalueRef<std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::swap ( LvalueRef::bind(field_ptr!(a , __base) ) , LvalueRef ::bind ( field_ptr!(b , __base) ) , )
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_> for std_set_int__std_less_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_set_int__std_less_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_int__std_less_int___std_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > ) -> Ptr< std_set_int__std_less_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_set_int__std_less_int___std_allocator_int__>(offset_of_field!(std_set_int__std_less_int___std_allocator_int__, __base))) } }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_31: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
}
pub fn swap_50(
    a: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    b: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::swap ( LvalueRef::bind(field_ptr!(a , __base) ) , LvalueRef ::bind ( field_ptr!(b , __base) ) , )
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_multiset_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_> for std_multiset_int__std_less_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_multiset_int__std_less_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_multiset_int__std_less_int___std_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ > ) -> Ptr< std_multiset_int__std_less_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_multiset_int__std_less_int___std_allocator_int__>(offset_of_field!(std_multiset_int__std_less_int___std_allocator_int__, __base))) } }
impl std_multiset_int__std_less_int___std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_multiset_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_multiset_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_32: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
}
pub fn swap_51(
    a: LvalueRef<std_multiset_int__std_less_int___std_allocator_int__>,
    b: LvalueRef<std_multiset_int__std_less_int___std_allocator_int__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::swap ( LvalueRef::bind(field_ptr!(a , __base) ) , LvalueRef ::bind ( field_ptr!(b , __base) ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return (value as usize);
    }
}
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__int__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_next_bucket_count_52(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_53.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_54.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_54.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_ne_55(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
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
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_33: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_33 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_55 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_33.as_pointer() ) , ) } ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_69_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_52 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_82_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_69_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_69_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_53: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_54: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_> for std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_34: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_35: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_35 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_82_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_37: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_37 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_69_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(192)]
pub struct S { #[offset(0)] #[byte_size(24)] pub m : std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ , #[offset(24)] #[byte_size(24)] pub s : std_set_int__std_less_int___std_allocator_int__ , #[offset(48)] #[byte_size(24)] pub l : std_list_int__std_allocator_int__ , #[offset(72)] #[byte_size(56)] pub u : std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ , #[offset(128)] #[byte_size(24)] pub v : CxxVector<i32> , #[offset(152)] #[byte_size(40)] pub p : (Value<i32>, Value<Vec<i8>>) , }
impl S {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<S>>) {
        let _a0 = _a0.const_cast();
        std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(field_ptr!(this, m), LvalueRef::bind(field_ptr!(_a0 , m) )) ;
        std_set_int__std_less_int___std_allocator_int__::constructor_3(
            field_ptr!(this, s),
            LvalueRef::bind(field_ptr!(_a0, s)),
        );
        std_list_int__std_allocator_int__::constructor_7(
            field_ptr!(this, l),
            LvalueRef::bind(field_ptr!(_a0, l)),
        );
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, u), LvalueRef::bind(field_ptr!(_a0 , u) )) ;
        CxxVector::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0, v)).bind_lvalue_const(),),
        );
        Constructor::construct(
            (field_ptr!(this, p)),
            ((field_ptr!(_a0, p)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_4(field_ptr!(this, m), RvalueRef::bind(field_ptr!(_a0 , m) )) ;
        std_set_int__std_less_int___std_allocator_int__::constructor_4(
            field_ptr!(this, s),
            RvalueRef::bind(field_ptr!(_a0, s)),
        );
        std_list_int__std_allocator_int__::constructor_9(
            field_ptr!(this, l),
            RvalueRef::bind(field_ptr!(_a0, l)),
        );
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_4(field_ptr!(this, u), RvalueRef::bind(field_ptr!(_a0 , u) )) ;
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        Constructor::construct((field_ptr!(this, p)), ((field_ptr!(_a0, p)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1(field_ptr!(this, m)) ;
        std_set_int__std_less_int___std_allocator_int__::constructor_1(field_ptr!(this, s));
        std_list_int__std_allocator_int__::constructor_1(field_ptr!(this, l));
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(field_ptr!(this, u)) ;
        CxxVector::construct((field_ptr!(this, v)), ());
        field!(this, p).write((Rc::new(RefCell::new(0_i32)), Rc::new(RefCell::new(vec![0]))));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, S::constructor_1());
    object!(b, S::constructor_1());
    {
        temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( { temporary!(__tmp_39 = Rc::new(RefCell::new(1 ))); std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(a .as_pointer() , m) ) , RvalueRef ::bind ( __tmp_39.as_pointer() ) , ) } ) ).as_pointer() ,) { (__tmp_38,) => { __tmp_38.with_mut(|__b0| {let mut __s = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __s.push(0); ((*__b0)) = __s;}) } }
    };
    {
        temporary!(__tmp_40: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_40 = Rc::new(RefCell::new(2)));
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_38 ( LvalueRef::bind(field_ptr!(field_ptr!(a .as_pointer() , s) , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_40.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_41 = Rc::new(RefCell::new(3)));
            std_list_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(field_ptr!(a.as_pointer(), l)),
                RvalueRef::bind(__tmp_41.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_42 = Rc::new(RefCell::new(4 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(field_ptr!(a .as_pointer() , u) ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , ) } ) ).as_pointer() .write( 5 )
    };
    CxxVector::push_back((field_ptr!(a.as_pointer(), v)).bind_lvalue(), (6));
    {
        temporary!(__tmp_43: Value<(Value<i32>, Value<Vec<i8>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (field_ptr!(a.as_pointer(), p)).bind_lvalue(),
            (temporary!(
                __tmp_43 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((7))),
                    Rc::new(RefCell::new(
                        ({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        })
                    ))
                )))
            ))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    printf!(
        b"%zu %zu %zu %zu %zu %d %s\n",
        ({
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(b .as_pointer() , m) , __base) ) , )
        }),
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(b .as_pointer() , s) , __base) ) , )
        }),
        ({
            std_list_int__std_allocator_int__::size(LvalueRef::bind(field_ptr!(b.as_pointer(), l)))
        }),
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(b .as_pointer() , u) , __base) ) , )
        }),
        ((*b.borrow()).v).size(),
        (*((*b.borrow()).p).0.borrow()),
        ({ ((*b.borrow()).p).1.decay() })
    );
    assign!(a = RvalueRef(b));
    {
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %zu %s\n" , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(a .as_pointer() , m) , __base) ) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(a .as_pointer() , s) , __base) ) , ) } ) , ((( { temporary!(__tmp_44 = Rc::new(RefCell::new(1 ))); std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(a .as_pointer() , m) ) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , ) } ) ).as_pointer() .decay()) )
    };
    object!(
        x,
        (std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___),
        |x| {
            temporary!(__tmp_46: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_45: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_11(x.clone(), ParameterObject::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_46 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((3 )))) , ] ) ))).decay() ), 2) )))) )
        }
    );
    object!(y, std_multimap_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
    ({
        swap_49(
            LvalueRef::bind(x.as_pointer()),
            LvalueRef::bind(y.as_pointer()),
        )
    });
    printf!(
        b"%zu %zu\n",
        ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::size ( LvalueRef::bind(field_ptr!(x .as_pointer() , __base) ) , )
        }),
        ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____false_::size ( LvalueRef::bind(field_ptr!(y .as_pointer() , __base) ) , )
        })
    );
    object!(
        t,
        (std_multiset_int__std_less_int___std_allocator_int__),
        |t| {
            temporary!(__tmp_48: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_47: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_multiset_int__std_less_int___std_allocator_int__::constructor_11(
                t.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_48 = Rc::new(RefCell::new(Box::<[_]>::from([1, 1,]))))
                            .decay()),
                        2
                    )))
                )),
            )
        }
    );
    object!(
        w,
        std_multiset_int__std_less_int___std_allocator_int__::constructor_1()
    );
    ({
        swap_51(
            LvalueRef::bind(t.as_pointer()),
            LvalueRef::bind(w.as_pointer()),
        )
    });
    printf!(
        b"%zu\n",
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::size ( LvalueRef::bind(field_ptr!(w .as_pointer() , __base) ) , )
        })
    );
    object!(c, (std_set_int__std_less_int___std_allocator_int__), |c| {
        temporary!(__tmp_50: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_49: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            c.clone(),
            ParameterObject::bind(temporary!(
                __tmp_49 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_50 = Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay()),
                    1
                )))
            )),
        )
    });
    object!(
        d,
        std_set_int__std_less_int___std_allocator_int__::constructor_1()
    );
    ({
        swap_50(
            LvalueRef::bind(c.as_pointer()),
            LvalueRef::bind(d.as_pointer()),
        )
    });
    printf!(
        b"%zu\n",
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(d .as_pointer() , __base) ) , )
        })
    );
    object!(
        e,
        (std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___),
        |e| {
            temporary!(__tmp_52: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_51: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::constructor_11(e.clone(), ParameterObject::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_52 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new((3 ))), Rc::new(RefCell::new((4 )))) , ] ) ))).decay() ), 2) )))) )
        }
    );
    object!(
        f,
        std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::constructor_1(
        )
    );
    ({
        swap_48(
            LvalueRef::bind(e.as_pointer()),
            LvalueRef::bind(f.as_pointer()),
        )
    });
    {
        temporary!(__tmp_53: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(f .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) )
    };
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let r: Ptr<i32> = {
        let __tmp_54 = i.as_pointer();
        __tmp_54.with_mut(|__v| {
            __v.prefix_inc();
        });
        __tmp_54
    };
    r.write(9);
    printf!(b"%d\n", (*i.borrow()));
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([3, 2, 1,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut k: i32 = 1;
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), (*k.prefix_inc()));
    {
        temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_55,
                Constructor::construct(
                    (__tmp_55.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (*k.prefix_dec()),
        )
    };
    printf!(
        b"%d %d %d\n",
        (({ (*v.borrow()).back() }).read()),
        (({ (*v.borrow()).element((0_usize)) }).read()),
        k
    );
    let pm : Value<(Value<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>, Value<i32>) > = Rc::new(RefCell::new(( Rc::new(RefCell::new(<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >::default_constructed())), Rc::new(RefCell::new(0_i32)), ) )) ;
    let _dtor_pm = DestroyGuard::new(&pm);
    {
        temporary!(__tmp_56: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_56 = Rc::new(RefCell::new(3 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind({ ((*pm.borrow()) ).0 .as_pointer()  }) , RvalueRef ::bind ( __tmp_56.as_pointer() ) , ) } ) ).as_pointer() .write( 4 )
    };
    object!(
        pn,
        (
            (
                Value<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
                Value<i32>
            )
        ),
        |pn| Constructor::construct((pn.clone()), ((pm.as_pointer()).bind_lvalue_const(),))
    );
    swap(
        (pm.as_pointer()).bind_lvalue(),
        (pn.as_pointer()).bind_lvalue(),
    );
    printf!(
        b"%zu\n",
        ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind({ field_ptr!(((*pn.borrow()) ).0 .as_pointer() , __base)  }) , )
        })
    );
    0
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
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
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
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_greater_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for S {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        S::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<()> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(
            __return.clone(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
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
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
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
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_4(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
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
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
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
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
