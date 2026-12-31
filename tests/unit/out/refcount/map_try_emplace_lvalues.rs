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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Item>);
    type Pointer = Ptr<(Value<i32>, Value<Item>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Item>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Item___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Item>);
    type Pointer = Ptr<(Value<i32>, Value<Item>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Item>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<i32>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<i32>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Ptr<i32>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<i32>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<i32>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Ptr<i32>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Held>);
    type Pointer = Ptr<(Value<i32>, Value<Held>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Held>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Held___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Held>);
    type Pointer = Ptr<(Value<i32>, Value<Held>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Held>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) ; type Pointer = Ptr< (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > ; type Reference = LvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) ; type Pointer = Ptr< (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
    args_4: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
                RvalueRef::bind((args_4).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<u32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<u8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Ptr<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_3(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: Ptr<i32>,
    args_4: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_4 = args_4.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_4(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                (args_3).clone(),
                RvalueRef::bind((args_4).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: Ptr<i32>,
    args_4: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_4 = args_4.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_5(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                (args_3).clone(),
                RvalueRef::bind((args_4).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_2_6(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_14 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: LvalueRef<Const<i32 >>, args_3: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_4: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, LvalueRef::bind((args_2 ).clone() ), RvalueRef::bind((args_3 ).clone() ), RvalueRef::bind((args_4 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: Ptr<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                (args_3).clone(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Item>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args: RvalueRef<(Value<i32>, Value<Item>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_4(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_5(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_21(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<u32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_22(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    args: RvalueRef<(Value<i32>, Value<u32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_23(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Ptr<i32>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_24(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Ptr<i32>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int_ptr__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Held>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_1_7(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    args: RvalueRef<(Value<i32>, Value<Held>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Held__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Held__::constructor_1_8(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_27 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>)> >>, args: RvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_28(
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
pub fn __cpp2rust_new_node_29(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_30(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_31(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_32(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_33(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_34(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_35(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >,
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
pub fn __cpp2rust_delete_36(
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
pub fn __cpp2rust_copied_37(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Item>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_38(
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
pub fn __cpp2rust_copied_39(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<u32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_40(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_41(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Held>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_42(
    __return: Ptr<
        CxxAllocator<(
            Value<i32>,
            Value<(
                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                Value<i32>,
            )>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_43(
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
pub fn __cpp2rust_same_allocator_44(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_45(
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
pub fn __cpp2rust_same_allocator_46(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_47(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_48(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_49(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_50(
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
pub fn __cpp2rust_takes_memory_51(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_52(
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
pub fn __cpp2rust_takes_memory_53(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_54(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_55(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_56(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_57(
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
pub fn __cpp2rust_move_allocator_58(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Item>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Item>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_59(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_60(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<u32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<u32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_61(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_62(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Held>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Held>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_63(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<i32>,
            Value<(
                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                Value<i32>,
            )>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<i32>,
            Value<(
                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                Value<i32>,
            )>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_64(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_65(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Item>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_66(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_67(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<u32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<u32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_68(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_69(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Held>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Held>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_70(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__Item_ {}
impl std___cpp2rust_key_of_map_int__Item_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Item>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__unsigned_int_ {}
impl std___cpp2rust_key_of_map_int__unsigned_int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<u32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ptr_ {}
impl std___cpp2rust_key_of_map_int__int_ptr_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Ptr<i32>>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__Held_ {}
impl std___cpp2rust_key_of_map_int__Held_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Held>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__
{}
impl std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__ { pub fn key ( value: LvalueRef<Const<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >>, ) -> LvalueRef<Const<i32 >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_30 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Item>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Item>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Item>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_31 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Item>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<u32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<u32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<u32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_32 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<u32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Ptr< i32 >>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Ptr< i32 >>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_33 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Ptr< i32 >>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Held>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Held>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Held>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_34 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Held>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_35 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>)>>::null() , } } } }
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_36 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() , } } } }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Item___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___std_allocator_std_pair_const_int__unsigned_int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int_ptr____std_pair_const_int__int_ptr___std_allocator_std_pair_const_int__int_ptr___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Held___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Held____std_pair_const_int__Held___std_allocator_std_pair_const_int__Held___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_5(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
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
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Item>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Item>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: LvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Item::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                LvalueRef::bind((args_2).clone()),
                (args_3.read()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<Item>::default());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<Item>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Item__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>(
                offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Item__, __base),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<u32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<u32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write(((args.read()) as u32));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<u32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Ptr<i32>>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Ptr<i32>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Ptr<i32>>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<Ptr<i32>>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_1_7(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Held>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_1_8(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Held>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Held::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                LvalueRef::bind((args).clone()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Held::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                LvalueRef::bind((args).clone()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<Held>::default());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: Ptr<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args_3 = args_3.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Held::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                (args_2).clone(),
                (args_3.read()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_2_5(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: Ptr<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args_3 = args_3.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Held::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                (args_2).clone(),
                (args_3.read()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    pub fn constructor_2_6(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Held::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                LvalueRef::bind((args).clone()),
            );
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<Held>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Held__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Held__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Held__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>(
                offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Held__, __base),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<i32 >>, args_2: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_3: RvalueRef<i32 >, ) { let key = key.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()) ) ;
( { pair_construct_71 ( (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(56)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(24)]
    pub value: (
        Value<i32>,
        Value<(
            Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            Value<i32>,
        )>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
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
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: Ptr<i8>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
pub fn __cpp2rust_tree_next_72(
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
pub fn __cpp2rust_tree_previous_73(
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
pub fn __cpp2rust_tree_replace_74(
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
pub fn __cpp2rust_tree_rotate_left_75(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_74((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_76(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_74((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_77(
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
                ({ __cpp2rust_tree_rotate_left_75((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_76((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_76((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_75((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
pub fn __cpp2rust_tree_is_black_78(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(link.with(|__s| __s.red)));
}
pub fn __cpp2rust_tree_erase_79(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if ({ (link).clone() } == { header.with(|__s| __s.left.clone()) }) {
        let __rhs = if ({ header.with(|__s| __s.left.clone()) } == {
            header.with(|__s| __s.right.clone())
        }) {
            (header).clone()
        } else {
            ({ __cpp2rust_tree_next_72((link).clone()) })
        };
        field!(header, left).write(__rhs);
        if ({ header.with(|__s| __s.left.clone()) } == { (header).clone() }) {
            field!(header, right).write((header).clone());
        }
    } else if ({ (link).clone() } == { header.with(|__s| __s.right.clone()) }) {
        let __rhs = ({ __cpp2rust_tree_previous_73((link).clone()) });
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((link.with(|__s| __s.left.clone())).is_null())
        || ((link.with(|__s| __s.right.clone())).is_null())
    {
        child = if !((link.with(|__s| __s.left.clone())).is_null()) {
            link.with(|__s| __s.left.clone())
        } else {
            link.with(|__s| __s.right.clone())
        };
        parent = link.with(|__s| __s.parent.clone());
        was_black = !(link.with(|__s| __s.red));
        ({ __cpp2rust_tree_replace_74((header).clone(), (link).clone(), (child).clone()) });
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
        'loop_: while !((next.with(|__s| __s.left.clone())).is_null()) {
            next = next.with(|__s| __s.left.clone());
        }
        child = next.with(|__s| __s.right.clone());
        was_black = !(next.with(|__s| __s.red));
        if ({ next.with(|__s| __s.parent.clone()) } == { (link).clone() }) {
            parent = (next).clone();
        } else {
            parent = next.with(|__s| __s.parent.clone());
            ({ __cpp2rust_tree_replace_74((header).clone(), (next).clone(), (child).clone()) });
            field!(next, right).write(link.with(|__s| __s.right.clone()));
            field!(next.with(|__s| __s.right.clone()), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_74((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(link.with(|__s| __s.left.clone()));
        field!(next.with(|__s| __s.left.clone()), parent).write((next).clone());
        field!(next, red).write(link.with(|__s| __s.red));
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { header.with(|__s| __s.parent.clone()) })
        && ({ __cpp2rust_tree_is_black_78((child).clone()) })
    {
        if ({ (child).clone() } == { parent.with(|__s| __s.left.clone()) }) {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.right.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_left_75((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            if ({ __cpp2rust_tree_is_black_78(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_78(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_78(sibling.with(|__s| __s.right.clone())) }) {
                field!(sibling.with(|__s| __s.left.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_right_76((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.right.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_left_75((header).clone(), (parent).clone()) });
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.left.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_right_76((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            if ({ __cpp2rust_tree_is_black_78(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_78(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_78(sibling.with(|__s| __s.left.clone())) }) {
                field!(sibling.with(|__s| __s.right.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_left_75((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.left.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_right_76((header).clone(), (parent).clone()) });
        }
        break;
    }
    if !((child).is_null()) {
        field!(child, red).write(false);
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
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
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
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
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
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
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
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Item>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Item__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Item>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Item__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Item>);
    type Pointer = Ptr<(Value<i32>, Value<Item>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Item>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Item>);
    type Pointer = Ptr<(Value<i32>, Value<Item>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Item>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<u32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<u32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<i32>, Value<Ptr<i32>>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Ptr<i32>>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__int_ptr__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<i32>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<i32>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Ptr<i32>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Ptr<i32>>);
    type Pointer = Ptr<(Value<i32>, Value<Ptr<i32>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Ptr<i32>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Held>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Held__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Held>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Held__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Held>);
    type Pointer = Ptr<(Value<i32>, Value<Held>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Held>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Held>);
    type Pointer = Ptr<(Value<i32>, Value<Held>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Held>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_72 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_72 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) ; type Pointer = Ptr< (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > ; type Reference = LvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) ; type Pointer = Ptr< (Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_72(this.with(|__s| __s.__link_.clone())) });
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
pub fn operator_eq_80(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_81(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_82(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_84(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_85(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_86(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_87(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_88(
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
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_38 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_72 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_80 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_80 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_81 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__tmp_2.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>) ), |range| ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_47 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_79 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_83 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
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
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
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
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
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
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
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
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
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
( { __cpp2rust_copy_allocator_66 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_59 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Item>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_37 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_44 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_82 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std_pair_const_int__struct_Item_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Item__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_9, ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Item__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_const_struct_std_pair_const_int__struct_Item__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Item__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_Item__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Item>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_Item_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Item>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_65 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_58 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<u32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_39 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_10 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_84 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_struct_std_pair_const_int__unsigned_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_12: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_12, ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_12.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_const_struct_std_pair_const_int__unsigned_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<u32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_char_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<u8 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__unsigned_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<u32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__unsigned_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<u32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_67 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_60 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_40 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_13 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_85 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__new_75_struct_std_pair_const_int__int_ptr_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_ptr_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_15: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_15, ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_15.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__new_75_const_struct_std_pair_const_int__int_ptr__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int_ptr__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int_ptr__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ptrref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<Ptr< i32 > >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int_ptr__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Ptr< i32 >>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Ptr< i32 >>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int_ptr__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_68 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_61 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<Held>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_41 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_16 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_86 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std_pair_const_int__struct_Held_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Held__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Held_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Held___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_18, ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Held__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_const_struct_std_pair_const_int__struct_Held__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Held__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Held__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int__ref_arr2arr_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2 : Ptr< i32 > , args_3: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_3 = args_3.as_pointer(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_intarr2arr_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2 : Ptr< i32 > , args_3: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_3 = args_3.as_pointer(); return ( { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.const_cast(); return ( { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_Held__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Held>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_Held_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Held>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Held__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_69 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_55 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_62 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_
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
    allocator_: CxxAllocator<(
        Value<i32>,
        Value<(
            Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            Value<i32>,
        )>,
    )>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_49 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_19 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_87 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__new_75_struct_std_pair_const_int__struct_std_pair_class_std_unique_ptr_struct_Noncopy___int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_21: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_21, ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_21.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_3: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); return ( { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_std_pair_class_std_unique_ptr_struct_Noncopy___int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_56 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_63 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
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
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_43 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_50 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_22: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_22 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_88 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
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
} previous = ( { __cpp2rust_tree_previous_73 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_77 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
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
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_24: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_24, ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_24.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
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
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_const_char__ref_arr9arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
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
( { __cpp2rust_copy_allocator_70 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_57 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_64 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__Item__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__Item__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_> for std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ {  fn upcast(__p: Ptr< std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___> for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > ) -> Ptr< std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>(offset_of_field!(std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___, __base))) } }
impl std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<Item> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_26: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(((*((*temporary!(__tmp_26, ( { std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_26.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_int_ref_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_27: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_27 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_28: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_28 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_28.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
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
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_30: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(((*((*temporary!(__tmp_30, ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_30.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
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
    pub fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_31: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_31 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_31.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_32: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_32 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_32.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_33: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_33 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__unsigned_int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__unsigned_int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_> for std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {  fn upcast(__p: Ptr< std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___> for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_ > ) -> Ptr< std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___>(offset_of_field!(std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___, __base))) } }
impl std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8_unsigned_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::__try_emplace_12_const_int_ref_unsigned_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_unsigned_char_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::__try_emplace_12_const_int_ref_unsigned_char_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_unsigned_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_34: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_34 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_unsigned_char_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<u8>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_35: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_35 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___std_allocator_std_pair_const_int__unsigned_int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_unsigned_char_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int_ptr__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int_ptr__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_> for std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ {  fn upcast(__p: Ptr< std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___> for std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_ > ) -> Ptr< std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___>(offset_of_field!(std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___, __base))) } }
impl std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8_int_ptrref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Ptr<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::__try_emplace_12_const_int_ref_int_ptrref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int_ptrref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Ptr<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_36: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_36 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int_ptr___std___cpp2rust_key_of_map_int__int_ptr___std_less_int___std_allocator_std_pair_const_int__int_ptr____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ptrref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__Held__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__Held__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_> for std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ {  fn upcast(__p: Ptr< std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___> for std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_ > ) -> Ptr< std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>(offset_of_field!(std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___, __base))) } }
impl std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<Held> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_38: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(((*((*temporary!(__tmp_38, ( { std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_38.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_const_int__ref_arr2arr_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: Ptr<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_2 = args_2.as_pointer();
        ({
            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_const_int__ref_arr2arr_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , (args_1 ).clone() , RvalueRef ::bind ( (args_2 ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_intarr2arr_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: Ptr<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_2 = args_2.as_pointer();
        ({
            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_intarr2arr_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , (args_1 ).clone() , RvalueRef ::bind ( (args_2 ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.const_cast();
        ({
            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_39: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_39 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_39.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_40: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_40 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_40.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_41: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_41 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_const_int__ref_arr2arr_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: Ptr<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_2 = args_2.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_42: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_42 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int__ref_arr2arr_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , (args_1 ).clone() , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_intarr2arr_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: Ptr<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_2 = args_2.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_43: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_43 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_intarr2arr_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , (args_1 ).clone() , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_44: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_44 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Held___std___cpp2rust_key_of_map_int__Held___std_less_int___std_allocator_std_pair_const_int__Held____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_pair_std_unique_ptr_Noncopy___int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_pair_std_unique_ptr_Noncopy___int___value_compare {}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_> for std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ {  fn upcast(__p: Ptr< std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____> for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ > ) -> Ptr< std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____>(offset_of_field!(std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____, __base))) } }
impl std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args_1: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_2: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); ( { std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::__try_emplace_12_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args_1: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ >, args_2: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_45: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_45 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_45.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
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
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8_const_char__ref_arr9arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.const_cast(); ( { std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::__try_emplace_12_const_int_ref_const_char__ref_arr9arr ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) } ) ;
return ;
;
} pub fn try_emplace_8_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.const_cast(); let args = args.as_pointer(); ( { std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::__try_emplace_12_const_int_ref_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_const_int_ref_const_char__ref_arr9arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_46: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_46 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_const_char__ref_arr9arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} fn __try_emplace_12_const_int_ref_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.const_cast(); let args = args.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_47: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_47 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_47.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Temporary_ {}
impl std_default_delete_Temporary_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Temporary>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((12usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Nested_ {}
impl std_default_delete_Nested_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Nested>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((12usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {}
impl std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Noncopy_ {}
impl std_default_delete_Noncopy_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Noncopy>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Temporary>,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Temporary>,
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Temporary>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Temporary>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Temporary_> =
            Rc::new(RefCell::new(<std_default_delete_Temporary_>::default()));
        std_default_delete_Temporary_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Temporary>) {
        let this = this.as_pointer();
        let mut old: Ptr<Temporary> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_Temporary_ptr_struct_std_default_delete_struct_Temporary__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Temporary>,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Nested>,
}
impl std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Nested>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Nested>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Nested_> =
            Rc::new(RefCell::new(<std_default_delete_Nested_>::default()));
        std_default_delete_Nested_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
}
impl std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std_unique_ptr_Temporary__std_default_delete_Temporary__ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std_unique_ptr_Temporary__std_default_delete_Temporary__ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ > = Rc::new(RefCell::new(<std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ >::default() )) ;
;
;
std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Noncopy>,
        _a1: LvalueRef<std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Noncopy>,
}
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Noncopy>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Noncopy>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Noncopy_> =
            Rc::new(RefCell::new(<std_default_delete_Noncopy_>::default()));
        std_default_delete_Noncopy_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Temporary>) {
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_,
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Temporary> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Temporary> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Temporary> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Temporary> {
        let this = this.as_pointer();
        let mut p: Ptr<Temporary> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Temporary>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Temporary>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__assign_8_struct_Temporary_ptr_struct_std_default_delete_struct_Temporary__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_Temporary__std_default_delete_Temporary__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Nested>) {
        std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Nested__std_default_delete_Nested__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_,
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Nested> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Nested__std_default_delete_Nested__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Nested>::null());
    }
}
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< std_unique_ptr_Temporary__std_default_delete_Temporary__ > , ) { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ , }
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__ > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . data_ . pointer_ .clone()) ) ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std_unique_ptr_Temporary__std_default_delete_Temporary__>::null() ) ;
} }
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Noncopy>) {
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_,
}
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Noncopy__std_default_delete_Noncopy__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Noncopy> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Noncopy> {
        let this = this.as_pointer();
        let mut p: Ptr<Noncopy> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Noncopy>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Noncopy>::null());
    }
}
pub fn make_unique_89(__return: Ptr<std_unique_ptr_Temporary__std_default_delete_Temporary__>) {
    std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Temporary as ZeroInitialization>::zero_init());
        Temporary::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_90(__return: Ptr<std_unique_ptr_Nested__std_default_delete_Nested__>) {
    std_unique_ptr_Nested__std_default_delete_Nested__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Nested as ZeroInitialization>::zero_init());
        Nested::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_91(
    __return: Ptr< std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ >,
    args: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
) {
    let args = args.as_pointer();
    std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::constructor_3_1(__return.clone(), { let __p = Ptr::alloc(<std_unique_ptr_Temporary__std_default_delete_Temporary__  as ZeroInitialization>::zero_init()); std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(__p.clone(), RvalueRef::bind((args ).clone() )) ;
__p } ) ;
    return;
}
pub fn make_unique_92(__return: Ptr<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>) {
    std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(<Noncopy>::default()),
    );
    return;
}
libcc2rs::shared_static!(
    pub static made_93: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static visits_94: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = counter.as_pointer();
        field!(this, value).write({
            {
                counter.with_mut(|__v| *__v = *__v + amount)
            };
            (counter.read())
        });
        (*made_93.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn receiver_95(
    m: LvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___>,
) -> LvalueRef<std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___> {
    let m = m.as_pointer();
    (*visits_94.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((m).clone());
}
pub fn place_96(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = n.as_pointer();
    (*visits_94.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((n).clone());
}
libcc2rs::shared_static!(
    pub static temporary_calls_97: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Temporary {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub data: Box<[i32]>,
}
impl Temporary {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(5);
        field!(this, data).write(Box::<[_]>::from([6, 7]));
        (*temporary_calls_97.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(12)]
    pub inner: Temporary,
}
impl Nested {
    pub fn constructor_1(this: Ptr<Self>) {
        Temporary::constructor_1(field_ptr!(this, inner));
    }
}
pub fn make_temporary_98() -> Temporary {
    return {
        let __v: Value<Temporary> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Temporary::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_nested_99() -> Nested {
    return {
        let __v: Value<Nested> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Nested::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_unique_89(field_ptr!(this, ptr)) });
    }
    pub fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            ({
                std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, ptr)),
                )
            }),
            n
        ));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(
            field_ptr!(this, ptr),
            RvalueRef::bind(field_ptr!(_a0, ptr)),
        );
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Noncopy {
    #[offset(0)]
    pub n: i32,
}
impl Noncopy {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        { Noncopy { n: 5 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Held {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i32>,
}
impl Held {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, n: LvalueRef<Const<i32>>) {
        let n = n.const_cast();
        field!(this, ptr).write((n).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, n: Ptr<i32>, mut _a1: i32) {
        field!(this, ptr).write((n).clone());
    }
}
impl Default for Held {
    fn default() -> Self {
        {
            Held {
                ptr: Ptr::<i32>::null(),
            }
        }
    }
}
libcc2rs::shared_static!(
    pub static global_values_100: Value<
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
    > = {
        let __static: Value<
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        > = {
            let __v: Value<
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(__v.as_pointer()) ;
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_values_100.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    pub static global_key_101: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static conditional_key_102: Value<i32> = Rc::new(RefCell::new(1));
);
libcc2rs::shared_static!(
    pub static owned_key_103: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static global_a_104: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static global_b_105: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static global_choose_106: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static global_temporary_107: Value<(
        Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_49: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(global_values_100.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( global_key_101.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( ( match temporary!(__tmp_49 = Rc::new(RefCell::new(( { make_temporary_98 ( ) } ) ))) { __tmp_48 => field_ptr!(__tmp_48, n) } ) ) , )
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }));
);
libcc2rs::shared_static!(
    pub static global_conditional_108: Value<(
        Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __v: Value<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(global_values_100.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( conditional_key_102.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( if global_choose_106 .with(|rc| *rc.borrow()) { ( { let __tmp_50 = global_a_104.with(|v| v.as_pointer()) ; __tmp_50.with_mut(|__v| { __v.prefix_inc(); }); __tmp_50 } ) } else { ( { let __tmp_51 = global_b_105.with(|v| v.as_pointer()) ; __tmp_51.with_mut(|__v| { __v.prefix_inc(); }); __tmp_51 } ) } ) , )
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
libcc2rs::shared_static!(
    pub static global_owned_109: Value<(
        Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_52: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(global_values_100.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( owned_key_103.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_52, ( { make_unique_89 ( __tmp_52.as_pointer() , ) } ) )) , ) } ) , n) ) , )
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        ({
            (*(*global_temporary_107.with(Value::clone).borrow())
                .1
                .borrow())
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind({
                            (*global_temporary_107.with(Value::clone).borrow())
                                .0
                                .as_pointer()
                        }),
                    )
                })
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5)
        })
    );
    assert!(
        ({
            (*(*global_owned_109.with(Value::clone).borrow()).1.borrow())
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind({
                            (*global_owned_109.with(Value::clone).borrow())
                                .0
                                .as_pointer()
                        }),
                    )
                })
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5)
        })
    );
    assert!(
        ({
            (*(*global_conditional_108.with(Value::clone).borrow())
                .1
                .borrow())
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind({
                            (*global_conditional_108.with(Value::clone).borrow())
                                .0
                                .as_pointer()
                        }),
                    )
                })
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1)
                && (global_a_104.with(|rc| *rc.borrow()) == 0)
                && (global_b_105.with(|rc| *rc.borrow()) == 1)
        })
    );
    object!(
        m,
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1(
        )
    );
    let key: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_53 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( counter .as_pointer() ) , RvalueRef ::bind ( __tmp_53.as_pointer() ) , )
            });
        }
    };
    made_93.with(|rc| *rc.borrow_mut() = 0);
    object!(
        hit,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |hit| {
            temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = ({ receiver_95(LvalueRef::bind(m.as_pointer())) }).as_pointer();
                temporary!(__tmp_54 = Rc::new(RefCell::new(2)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(__object) , hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { let __tmp_55 = (( { place_96 ( LvalueRef ::bind ( counter .as_pointer() ) , ) } ) ).as_pointer() ; __tmp_55.with_mut(|__v| { __v.prefix_inc(); }); __tmp_55 } ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , )
            })
        }
    );
    assert!(
        ({
            ((*counter.borrow()) == 4)
                && (made_93.with(|rc| *rc.borrow()) == 0)
                && (visits_94.with(|rc| *rc.borrow()) == 2)
                && (!(*(*hit.borrow()).1.borrow()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        inserted,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |inserted| {
            temporary!(__tmp_56: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_56 = Rc::new(RefCell::new(2)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , inserted.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { let __tmp_57 = counter .as_pointer() ; __tmp_57.with_mut(|__v| { __v.prefix_inc(); }); __tmp_57 } ) , RvalueRef ::bind ( __tmp_56.as_pointer() ) , )
            })
        }
    );
    assert!(
        ({
            ((*counter.borrow()) == 7)
                && (made_93.with(|rc| *rc.borrow()) == 1)
                && (*(*inserted.borrow()).1.borrow())
        })
    );
    object!(
        assigned,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |assigned| {
            temporary!(__tmp_58: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_58 = Rc::new(RefCell::new(2)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , assigned.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( match ({ 9  }, counter .as_pointer() ) { (__tmp_60, __tmp_59) => { __tmp_59.write(__tmp_60); __tmp_59 } } ) , RvalueRef ::bind ( __tmp_58.as_pointer() ) , )
            })
        }
    );
    assert!(
        ({
            ((*counter.borrow()) == 9)
                && (made_93.with(|rc| *rc.borrow()) == 1)
                && (!(*(*assigned.borrow()).1.borrow()))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(
        compound,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |compound| {
            temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_61 = Rc::new(RefCell::new(2)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , compound.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( match ({ 4  }, counter .as_pointer() ) { (__tmp_63, __tmp_62) => { __tmp_62.with_mut(|__v| *__v = (*__v) + __tmp_63 ); __tmp_62 } } ) , RvalueRef ::bind ( __tmp_61.as_pointer() ) , )
            })
        }
    );
    assert!(
        ({
            ((*counter.borrow()) == 15)
                && (made_93.with(|rc| *rc.borrow()) == 2)
                && (*(*compound.borrow()).1.borrow())
        })
    );
    assert!(
        ({
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                    LvalueRef::bind({ (*inserted.borrow()).0.as_pointer() }),
                )
            })
            .with(|__s| (*(__s).1.borrow()).value)
                == 7)
                && (({
                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                        LvalueRef::bind({ (*compound.borrow()).0.as_pointer() }),
                    )
                })
                .with(|__s| (*(__s).1.borrow()).value)
                    == 15)
        })
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    let mut index: i32 = 0;
    (*key.borrow_mut()).prefix_inc();
    {
        temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_64 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { let __tmp_65 = array .decay() .offset(index . postfix_inc () ) ; __tmp_65.with_mut(|__v| { __v.prefix_inc(); }); __tmp_65 } ) , RvalueRef ::bind ( __tmp_64.as_pointer() ) , )
            });
        }
    };
    assert!(
        ({
            (index == 1)
                && ((*array.borrow())[(0) as usize] == 4)
                && (made_93.with(|rc| *rc.borrow()) == 3)
        })
    );
    (*key.borrow_mut()).prefix_inc();
    {
        temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_66 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( match ({ 5  }, array .decay() .offset(index . postfix_inc () ) ) { (__tmp_68, __tmp_67) => { __tmp_67.write(__tmp_68); __tmp_67 } } ) , RvalueRef ::bind ( __tmp_66.as_pointer() ) , )
            });
        }
    };
    assert!(
        ({
            (index == 2)
                && ((*array.borrow())[(1) as usize] == 8)
                && (made_93.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_69 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { match ({ ( (*counter.borrow()) + 1 )  }, counter .as_pointer() ) { (__tmp_71, __tmp_70) => { __tmp_70.write(__tmp_71); __tmp_70 } }  } ) , RvalueRef ::bind ( __tmp_69.as_pointer() ) , )
            });
        }
    };
    assert!(({ ((*counter.borrow()) == 16) && (made_93.with(|rc| *rc.borrow()) == 4) }));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(0));
    let mut choose: bool = false;
    {
        temporary!(__tmp_72: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_72 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( if choose { ( { let __tmp_73 = a .as_pointer() ; __tmp_73.with_mut(|__v| { __v.prefix_inc(); }); __tmp_73 } ) } else { ( { let __tmp_74 = b .as_pointer() ; __tmp_74.with_mut(|__v| { __v.prefix_inc(); }); __tmp_74 } ) } ) , RvalueRef ::bind ( __tmp_72.as_pointer() ) , )
            });
        }
    };
    assert!(
        ({
            ((*a.borrow()) == 0) && ((*b.borrow()) == 1) && (made_93.with(|rc| *rc.borrow()) == 4)
        })
    );
    choose = true;
    {
        temporary!(__tmp_75: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_75 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( if choose { ( { let __tmp_76 = a .as_pointer() ; __tmp_76.with_mut(|__v| { __v.prefix_inc(); }); __tmp_76 } ) } else { ( { let __tmp_77 = b .as_pointer() ; __tmp_77.with_mut(|__v| { __v.prefix_inc(); }); __tmp_77 } ) } ) , RvalueRef ::bind ( __tmp_75.as_pointer() ) , )
            });
        }
    };
    assert!(
        ({
            ((*a.borrow()) == 1) && ((*b.borrow()) == 1) && (made_93.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_78 = Rc::new(RefCell::new(3)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { { (*counter.borrow_mut()) . postfix_inc () ;
counter .as_pointer() }  } ) , RvalueRef ::bind ( __tmp_78.as_pointer() ) , )
            });
        }
    };
    assert!(({ ((*counter.borrow()) == 17) && (made_93.with(|rc| *rc.borrow()) == 4) }));
    object!(unsigned_map, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_1());
    let n: Value<u32> = Rc::new(RefCell::new(!0_u32));
    object!(
        wrapped,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
                Value<bool>
            )
        ),
        |wrapped| ({
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::try_emplace_8_unsigned_int_ref ( LvalueRef::bind(unsigned_map .as_pointer() ) , wrapped.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( match ({ 1_u32  }, n .as_pointer() ) { (__tmp_80, __tmp_79) => { __tmp_79.with_mut(|__v| *__v = (*__v) . wrapping_add ( __tmp_80 ) ); __tmp_79 } } ) , )
        })
    );
    assert!(
        ({
            ( ( (*n.borrow()) == 0_u32 ) ) && ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind({ ((*wrapped.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) == 0_u32 ) )
        })
    );
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([255_u8, 0_u8])));
    index = 0;
    (*key.borrow_mut()).prefix_inc();
    object!(
        narrowed,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
                Value<bool>
            )
        ),
        |narrowed| ({
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::try_emplace_8_unsigned_char_ref ( LvalueRef::bind(unsigned_map .as_pointer() ) , narrowed.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( match ({ 2  }, bytes .decay() .offset(index . postfix_inc () ) ) { (__tmp_82, __tmp_81) => { __tmp_81.with_mut(|__v| *__v = ( ( (*__v) as i32 ) + __tmp_82 ) as u8 ); __tmp_81 } } ) , )
        })
    );
    assert!(
        ({
            ( ( index == 1 ) ) && ( ( ( (*bytes.borrow()) [(0 ) as usize] as i32 ) == 1 ) ) && ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind({ ((*narrowed.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) == 1_u32 ) )
        })
    );
    object!(
        changed,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    ({
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::operator_index_3(
            LvalueRef::bind(changed.as_pointer()),
            LvalueRef::bind(key.as_pointer()),
        )
    })
    .as_pointer()
    .write(10);
    let effects: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        erased,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |erased| ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(changed .as_pointer() ) , erased.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::erase_48 ( LvalueRef::bind(field_ptr!(changed .as_pointer() , __base) ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ;
{ let __tmp_83 = effects .as_pointer() ; __tmp_83.with_mut(|__v| { __v.prefix_inc(); }); __tmp_83 } } ) , )
        })
    );
    assert!(
        ({
            ((*effects.borrow()) == 1)
                && (*(*erased.borrow()).1.borrow())
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind({ (*erased.borrow()).0.as_pointer() }),
                    )
                })
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1)
        })
    );
    object!(
        updated,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |updated| ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(changed .as_pointer() ) , updated.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(changed .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); }) ;
{ let __tmp_84 = effects .as_pointer() ; __tmp_84.with_mut(|__v| { __v.prefix_inc(); }); __tmp_84 } } ) , )
        })
    );
    assert!(
        ({
            ((*effects.borrow()) == 2)
                && (!(*(*updated.borrow()).1.borrow()))
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind({ (*updated.borrow()).0.as_pointer() }),
                    )
                })
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
        })
    );
    object!(pointers, std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::constructor_1());
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(array.decay()));
    object!(
        pointer,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_>,
                Value<bool>
            )
        ),
        |pointer| ({
            std_map_int__int_ptr__std_less_int___std_allocator_std_pair_const_int__int_ptr___::try_emplace_8_int_ptrref ( LvalueRef::bind(pointers .as_pointer() ) , pointer.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( match ({ 1  }, p .as_pointer() ) { (__tmp_86, __tmp_85) => { __tmp_85.with_mut(|__v| *__v = ((*__v)).offset((__tmp_86 as isize))); __tmp_85 } } ) , )
        })
    );
    assert!(
        ({
            ({ (*p.borrow()).clone() } == { array.decay().offset((1) as isize) })
                && ({
                    ((*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ :: operator_arrow ( LvalueRef::bind({ ((*pointer.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) ).clone()
                } == { (*p.borrow()).clone() })
        })
    );
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(values .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer() .write( 42 ) ;
                        }
                    }
                }
                let moved: Value<i32> = Rc::new(RefCell::new(0));
                let forwarded: Value<i32> = Rc::new(RefCell::new(0));
                let xvalue: Value<i32> = Rc::new(RefCell::new(0));
                let lvalue: Value<i32> = Rc::new(RefCell::new(0));
                let assigned: Value<i32> = Rc::new(RefCell::new(0));
                let nested: Value<i32> = Rc::new(RefCell::new(0));
                object!(
                    r0,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |r0| ({
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , r0.clone() , LvalueRef ::bind ( keys .decay() .offset(0 ) ) , RvalueRef ::bind ( { let __tmp_87 = moved .as_pointer() ; __tmp_87.with_mut(|__v| { __v.prefix_inc(); }); __tmp_87 } ) , )
                    })
                );
                object!(
                    r1,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |r1| ({
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , r1.clone() , LvalueRef ::bind ( keys .decay() .offset(1 ) ) , LvalueRef ::bind ( { let __tmp_88 = forwarded .as_pointer() ; __tmp_88.with_mut(|__v| { __v.prefix_inc(); }); __tmp_88 } ) , )
                    })
                );
                object!(
                    r2,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |r2| ({
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , r2.clone() , LvalueRef ::bind ( keys .decay() .offset(2 ) ) , RvalueRef ::bind ( { let __tmp_89 = xvalue .as_pointer() ; __tmp_89.with_mut(|__v| { __v.prefix_inc(); }); __tmp_89 } ) , )
                    })
                );
                object!(
                    r3,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |r3| ({
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , r3.clone() , LvalueRef ::bind ( keys .decay() .offset(3 ) ) , LvalueRef ::bind ( { let __tmp_90 = lvalue .as_pointer() ; __tmp_90.with_mut(|__v| { __v.prefix_inc(); }); __tmp_90 } ) , )
                    })
                );
                object!(
                    r4,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |r4| ({
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , r4.clone() , LvalueRef ::bind ( keys .decay() .offset(4 ) ) , RvalueRef ::bind ( match ({ 5  }, assigned .as_pointer() ) { (__tmp_92, __tmp_91) => { __tmp_91.write(__tmp_92); __tmp_91 } } ) , )
                    })
                );
                object!(
                    r5,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |r5| ({
                        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , r5.clone() , LvalueRef ::bind ( keys .decay() .offset(5 ) ) , RvalueRef ::bind ( match ({ 1  }, nested .as_pointer() ) { (__tmp_94, __tmp_93) => { __tmp_93.with_mut(|__v| *__v = (*__v) + __tmp_94 ); __tmp_93 } } ) , )
                    })
                );
                assert!(
                    ({
                        ((*moved.borrow()) == 1)
                            && ((*forwarded.borrow()) == 1)
                            && ((*xvalue.borrow()) == 1)
                            && ((*lvalue.borrow()) == 1)
                            && ((*assigned.borrow()) == 5)
                            && ((*nested.borrow()) == 1)
                    })
                );
                assert!(
                    ({
                        (((*(*r0.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r1.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r2.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r3.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r4.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r5.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let k: Value<i32> = Rc::new(RefCell::new(((*__begin2.borrow()).read())));
                        assert!((( ((( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(values .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer().read()) == ( if ( hit != 0 ) { 42 } else { if ( (*k.borrow()) == 4 ) { 5 } else { 1 } } ) ) ));
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(selected, std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1());
                            let keys: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                            if (hit != 0) {
                                {
                                    let __begin4: Value<Ptr<i32>> =
                                        Rc::new(RefCell::new(keys.decay()));
                                    let __end4: Value<Ptr<i32>> = Rc::new(RefCell::new(
                                        keys.decay().offset((3_i64) as isize),
                                    ));
                                    'loop_: for _ in Iterator::new(
                                        (__begin4.as_pointer()).bind_lvalue(),
                                        (__end4.as_pointer()).bind_lvalue_const(),
                                    ) {
                                        let k: Value<i32> =
                                            Rc::new(RefCell::new(((*__begin4.borrow()).read())));
                                        field!((( { std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___ :: operator_index_3 ( LvalueRef::bind(selected .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer(), value) .write( 42 ) ;
                                    }
                                }
                            }
                            let a: Value<i32> = Rc::new(RefCell::new(0));
                            let b: Value<i32> = Rc::new(RefCell::new(0));
                            let c: Value<i32> = Rc::new(RefCell::new(0));
                            let d: Value<i32> = Rc::new(RefCell::new(0));
                            let e: Value<i32> = Rc::new(RefCell::new(0));
                            let f: Value<i32> = Rc::new(RefCell::new(0));
                            object!(prefix, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) ), |prefix| { temporary!(__tmp_95: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_95 = Rc::new(RefCell::new(2 ))); std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(selected .as_pointer() ) , prefix.clone() , LvalueRef ::bind ( keys .decay() .offset(0 ) ) , LvalueRef ::bind ( if ( choose != 0 ) { ( { let __tmp_96 = a .as_pointer() ; __tmp_96.with_mut(|__v| { __v.prefix_inc(); }); __tmp_96 } ) } else { ( { let __tmp_97 = b .as_pointer() ; __tmp_97.with_mut(|__v| { __v.prefix_inc(); }); __tmp_97 } ) } ) , RvalueRef ::bind ( __tmp_95.as_pointer() ) , ) } )  });
                            object!(assignment, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) ), |assignment| { temporary!(__tmp_98: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_98 = Rc::new(RefCell::new(2 ))); std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(selected .as_pointer() ) , assignment.clone() , LvalueRef ::bind ( keys .decay() .offset(1 ) ) , LvalueRef ::bind ( if ( choose != 0 ) { ( ( match ({ 5  }, c .as_pointer() ) { (__tmp_100, __tmp_99) => { __tmp_99.write(__tmp_100); __tmp_99 } } ) ) } else { ( ( match ({ 6  }, d .as_pointer() ) { (__tmp_102, __tmp_101) => { __tmp_101.write(__tmp_102); __tmp_101 } } ) ) } ) , RvalueRef ::bind ( __tmp_98.as_pointer() ) , ) } )  });
                            object!(compound, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) ), |compound| { temporary!(__tmp_103: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_103 = Rc::new(RefCell::new(2 ))); std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int_ref_int ( LvalueRef::bind(selected .as_pointer() ) , compound.clone() , LvalueRef ::bind ( keys .decay() .offset(2 ) ) , LvalueRef ::bind ( if ( choose != 0 ) { ( ( match ({ 1  }, e .as_pointer() ) { (__tmp_105, __tmp_104) => { __tmp_104.with_mut(|__v| *__v = (*__v) + __tmp_105 ); __tmp_104 } } ) ) } else { ( ( match ({ 2  }, f .as_pointer() ) { (__tmp_107, __tmp_106) => { __tmp_106.with_mut(|__v| *__v = (*__v) + __tmp_107 ); __tmp_106 } } ) ) } ) , RvalueRef ::bind ( __tmp_103.as_pointer() ) , ) } )  });
                            assert!(
                                ({
                                    ((*a.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*b.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 1 } else { 3 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*c.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 5 } else { 7 })
                                        } else {
                                            0
                                        }))
                                        && ((*d.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 6 } else { 8 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*e.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*f.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 2 } else { 4 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    (((*(*prefix.borrow()).1.borrow()) as i32)
                                        == (!(hit != 0) as i32))
                                        && (((*(*assignment.borrow()).1.borrow()) as i32)
                                            == (!(hit != 0) as i32))
                                        && (((*(*compound.borrow()).1.borrow()) as i32)
                                            == (!(hit != 0) as i32))
                                })
                            );
                            assert!(
                                ({
                                    ( ( { std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind({ ((*prefix.borrow()) ).0 .as_pointer()  }) , ) } ) .with(|__s| (*(__s ).1.borrow()) . value ) == ( if ( hit != 0 ) { 42 } else { 3 } ) )
                                })
                            );
                            assert!(
                                ({
                                    ( ( { std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind({ ((*assignment.borrow()) ).0 .as_pointer()  }) , ) } ) .with(|__s| (*(__s ).1.borrow()) . value ) == ( if ( hit != 0 ) { 42 } else { if ( choose != 0 ) { 7 } else { 8 } } ) )
                                })
                            );
                            assert!(
                                ({
                                    ( ( { std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ :: operator_arrow ( LvalueRef::bind({ ((*compound.borrow()) ).0 .as_pointer()  }) , ) } ) .with(|__s| (*(__s ).1.borrow()) . value ) == ( if ( hit != 0 ) { 42 } else { if ( choose != 0 ) { 3 } else { 4 } } ) )
                                })
                            );
                        }
                        choose.prefix_inc();
                    }
                }
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((3_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(values .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer() .write( 42 ) ;
                        }
                    }
                }
                let mut before: i32 = temporary_calls_97.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                object!(
                    member,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |member| {
                        temporary!(__tmp_109: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , member.clone() , LvalueRef ::bind ( keys .decay() .offset(0 ) ) , RvalueRef ::bind ( ( match temporary!(__tmp_109 = Rc::new(RefCell::new(( { make_temporary_98 ( ) } ) ))) { __tmp_108 => field_ptr!(__tmp_108, n) } ) ) , )
                        })
                    }
                );
                object!(
                    nested,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |nested| {
                        temporary!(__tmp_111: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , nested.clone() , LvalueRef ::bind ( keys .decay() .offset(1 ) ) , RvalueRef ::bind ( ( match temporary!(__tmp_111 = Rc::new(RefCell::new(( { make_nested_99 ( ) } ) ))) { __tmp_110 => field_ptr!(field_ptr!(__tmp_110, inner) , n) } ) ) , )
                        })
                    }
                );
                object!(
                    element,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |element| {
                        temporary!(__tmp_113: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(values .as_pointer() ) , element.clone() , LvalueRef ::bind ( keys .decay() .offset(2 ) ) , RvalueRef ::bind ( ( match temporary!(__tmp_113 = Rc::new(RefCell::new(( { make_temporary_98 ( ) } ) ))) { __tmp_112 => array_field_ptr!(__tmp_112, data) } ) . offset ( ( index . postfix_inc () ) as isize ) ) , )
                        })
                    }
                );
                assert!(
                    ((temporary_calls_97.with(|rc| *rc.borrow()) == (before + 3)) && (index == 1))
                );
                assert!(
                    ({
                        (((*(*member.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*nested.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*element.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                assert!(
                    ({
                        ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind({ ((*member.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) == ( if ( hit != 0 ) { 42 } else { 5 } ) ) ) && ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind({ ((*nested.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) == ( if ( hit != 0 ) { 42 } else { 5 } ) ) ) && ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind({ ((*element.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) == ( if ( hit != 0 ) { 42 } else { 6 } ) ) )
                    })
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(references, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    ({
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int_ref ( LvalueRef::bind(references .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( ordinary .as_pointer() ) , )
                                    });
                                };
                            }
                            before = temporary_calls_97.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_115: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_117: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        ({
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int ( LvalueRef::bind(references .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( if ( choose != 0 ) { ( match temporary!(__tmp_115 = Rc::new(RefCell::new(( { make_nested_99 ( ) } ) ))) { __tmp_114 => field_ptr!(field_ptr!(__tmp_114, inner) , n) } ) } else { ( match temporary!(__tmp_117 = Rc::new(RefCell::new(( { make_temporary_98 ( ) } ) ))) { __tmp_116 => array_field_ptr!(__tmp_116, data) } ) . offset ( ( index . postfix_inc () ) as isize ) } ) , )
                                        });
                                    };
                                    value = ( (( { std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(references .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . ptr .clone()) .read() )
                                }
                            };
                            assert!(
                                ((temporary_calls_97.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(arrays, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let ordinary_array: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([9, 10])));
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_118: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        ({
                                            temporary!(__tmp_118 = Rc::new(RefCell::new(0)));
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_const_int__ref_arr2arr_int ( LvalueRef::bind(arrays .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , ordinary_array .decay() , RvalueRef ::bind ( __tmp_118.as_pointer() ) , )
                                        });
                                    }
                                };
                            }
                            before = temporary_calls_97.with(|rc| *rc.borrow());
                            {
                                temporary!(__tmp_119: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_121: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_123: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        ({
                                            temporary!(__tmp_119 = Rc::new(RefCell::new(0)));
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_intarr2arr_int ( LvalueRef::bind(arrays .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , if ( choose != 0 ) { ( match temporary!(__tmp_121 = Rc::new(RefCell::new(( { make_nested_99 ( ) } ) ))) { __tmp_120 => array_field_ptr!(field_ptr!(__tmp_120, inner) , data) } ) } else { ( match temporary!(__tmp_123 = Rc::new(RefCell::new(( { make_temporary_98 ( ) } ) ))) { __tmp_122 => array_field_ptr!(__tmp_122, data) } ) } , RvalueRef ::bind ( __tmp_119.as_pointer() ) , )
                                        });
                                    };
                                    value = ( elem!((( { std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(arrays .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . ptr .clone()) , 1 ) .read() )
                                }
                            };
                            assert!(
                                ((temporary_calls_97.with(|rc| *rc.borrow()) == (before + 1))
                                    && (value == (if (hit != 0) { 10 } else { 7 })))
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
        'loop_: while (hit < 2) {
            'for_body: {
                object!(values, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let k: Value<i32> =
                                Rc::new(RefCell::new(((*__begin3.borrow()).read())));
                            (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(values .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer() .write( 42 ) ;
                        }
                    }
                }
                let mut before: i32 = temporary_calls_97.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                object!(
                    arrow,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |arrow| {
                        temporary!(__tmp_124: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , arrow.clone() , LvalueRef ::bind ( keys .decay() .offset(0 ) ) , LvalueRef ::bind ( field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_124, ( { make_unique_89 ( __tmp_124.as_pointer() , ) } ) )) , ) } ) , n) ) , )
                        })
                    }
                );
                object!(
                    nested,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |nested| {
                        temporary!(__tmp_125: Value<std_unique_ptr_Nested__std_default_delete_Nested__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , nested.clone() , LvalueRef ::bind ( keys .decay() .offset(1 ) ) , LvalueRef ::bind ( field_ptr!(field_ptr!(( { std_unique_ptr_Nested__std_default_delete_Nested__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_125, ( { make_unique_90 ( __tmp_125.as_pointer() , ) } ) )) , ) } ) , inner) , n) ) , )
                        })
                    }
                );
                object!(
                    element,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |element| {
                        temporary!(__tmp_126: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , element.clone() , LvalueRef ::bind ( keys .decay() .offset(2 ) ) , LvalueRef ::bind ( array_field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_126, ( { make_unique_89 ( __tmp_126.as_pointer() , ) } ) )) , ) } ) , data) . offset ( ( index . postfix_inc () ) as isize ) ) , )
                        })
                    }
                );
                object!(
                    get,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |get| {
                        temporary!(__tmp_127: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , get.clone() , LvalueRef ::bind ( keys .decay() .offset(3 ) ) , LvalueRef ::bind ( field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__::get ( LvalueRef::bind(temporary!(__tmp_127, ( { make_unique_89 ( __tmp_127.as_pointer() , ) } ) )) , ) } ) , n) ) , )
                        })
                    }
                );
                object!(
                    deref,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |deref| {
                        temporary!(__tmp_128: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , deref.clone() , LvalueRef ::bind ( keys .decay() .offset(4 ) ) , LvalueRef ::bind ( field_ptr!(( (( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_128, ( { make_unique_89 ( __tmp_128.as_pointer() , ) } ) )) , ) } ) ).as_pointer() ) , n) ) , )
                        })
                    }
                );
                object!(
                    indirect,
                    (
                        (
                            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                            Value<bool>
                        )
                    ),
                    |indirect| {
                        temporary!(__tmp_130: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_129: Value<std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(values .as_pointer() ) , indirect.clone() , LvalueRef ::bind ( keys .decay() .offset(5 ) ) , LvalueRef ::bind ( field_ptr!(( (( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind((( { std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_129, ( { temporary!(__tmp_130, ( { make_unique_89 ( __tmp_130.as_pointer() , ) } ) ); make_unique_91 ( __tmp_129.as_pointer() , RvalueRef ::bind ( __tmp_130.as_pointer() ) , ) } ) )) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer() ) , n) ) , )
                        })
                    }
                );
                assert!(
                    ((temporary_calls_97.with(|rc| *rc.borrow()) == (before + 6)) && (index == 1))
                );
                assert!(
                    ({
                        (((*(*arrow.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*nested.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*element.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*get.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*deref.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*indirect.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let k: Value<i32> = Rc::new(RefCell::new(((*__begin2.borrow()).read())));
                        assert!((( ((( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(values .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer().read()) == ( if ( hit != 0 ) { 42 } else { if ( (*k.borrow()) == 2 ) { 6 } else { 5 } } ) ) ));
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            object!(references, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    ({
                                        std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int_ref ( LvalueRef::bind(references .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( ordinary .as_pointer() ) , )
                                    });
                                };
                            }
                            before = temporary_calls_97.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_131: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_132: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        ({
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_int_ref ( LvalueRef::bind(references .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( if ( choose != 0 ) { ( field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_131, ( { make_unique_89 ( __tmp_131.as_pointer() , ) } ) )) , ) } ) , n) ) } else { ( array_field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_132, ( { make_unique_89 ( __tmp_132.as_pointer() , ) } ) )) , ) } ) , data) . offset ( ( index . postfix_inc () ) as isize ) ) } ) , )
                                        });
                                    };
                                    value = ( (( { std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(references .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . ptr .clone()) .read() )
                                }
                            };
                            assert!(
                                ((temporary_calls_97.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(owners, std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::constructor_1());
                            {
                                temporary!(__tmp_133: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        ({
                                            std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___::try_emplace_8_const_int_ref ( LvalueRef::bind(owners .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( (( { Owner::value ( LvalueRef::bind(temporary!(__tmp_133, Owner::constructor_1(__tmp_133.as_pointer()) )) , ) } ) ).const_cast() ) , )
                                        });
                                    };
                                    value = ( (( { std_map_int__Held__std_less_int___std_allocator_std_pair_const_int__Held___ :: operator_index_3 ( LvalueRef::bind(owners .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . ptr .clone()) .read() )
                                }
                            };
                            assert!((value == 5));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    object!(move_only, std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::constructor_1());
    object!(move_new, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_>, Value<bool>) ), |move_new| { temporary!(__tmp_134: Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_135: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_134, ( { make_unique_92 ( __tmp_134.as_pointer() , ) } ) ); temporary!(__tmp_135 = Rc::new(RefCell::new(7 ))); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(move_only .as_pointer() ) , move_new.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( __tmp_134.as_pointer() ) , RvalueRef ::bind ( __tmp_135.as_pointer() ) , ) } )  });
    object!(move_hit, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_>, Value<bool>) ), |move_hit| { temporary!(__tmp_136: Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_137: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_136, ( { make_unique_92 ( __tmp_136.as_pointer() , ) } ) ); temporary!(__tmp_137 = Rc::new(RefCell::new(9 ))); std_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int___std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____::try_emplace_8_class_std_unique_ptr_struct_Noncopy__int ( LvalueRef::bind(move_only .as_pointer() ) , move_hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( __tmp_136.as_pointer() ) , RvalueRef ::bind ( __tmp_137.as_pointer() ) , ) } )  });
    assert!(({ (*(*move_new.borrow()).1.borrow()) && (!(*(*move_hit.borrow()).1.borrow())) }));
    assert!(
        ({
            ( ( ( { std_unique_ptr_Noncopy__std_default_delete_Noncopy__ :: operator_arrow ( LvalueRef::bind({ ((*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_arrow ( LvalueRef::bind({ ((*move_new.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) ).0 .as_pointer()  }) , ) } ) .with(|__s| __s . n ) == 5 ) ) && ( ( (*((*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ :: operator_arrow ( LvalueRef::bind({ ((*move_hit.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) ).1.borrow()) == 7 ) )
        })
    );
    object!(strings, std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"value")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let __v: Value<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_8_const_char__ref_arr9arr ( LvalueRef::bind(strings .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"original" ) , )
        });
    };
    object!(string_hit, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) ), |string_hit| ( { std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_8_class_std_basic_string_char_ ( LvalueRef::bind(strings .as_pointer() ) , string_hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( { { (*visits_94.with(Value::clone).borrow_mut()) . prefix_inc () ;
text .as_pointer() }  } ) , ) } ) );
    assert!(
        ({
            (visits_94.with(|rc| *rc.borrow()) == 3)
                && (!(*(*string_hit.borrow()).1.borrow()))
                && ((Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                    (*text.borrow())[..(*text.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    (*key.borrow_mut()).prefix_inc();
    object!(string_new, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>, Value<bool>) ), |string_new| ( { std_map_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::try_emplace_8_class_std_basic_string_char_ ( LvalueRef::bind(strings .as_pointer() ) , string_new.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( { { (*visits_94.with(Value::clone).borrow_mut()) . prefix_inc () ;
text .as_pointer() }  } ) , ) } ) );
    assert!(
        ({
            ( ( visits_94 .with(|rc| *rc.borrow()) == 4 ) ) && ( (*((*string_new.borrow()) ).1.borrow()) ) && ( match ((( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind({ ((*string_new.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1 .as_pointer() ,) { (__tmp_138,) => { (Ptr::<i8 >::from_string_literal(b"value" ) ).with_c_str(|__s| ((*__tmp_138.upgrade().deref()) )[..((*__tmp_138.upgrade().deref()) ).len().saturating_sub(1)] == *__s) } } )
        })
    );
    return 0;
}
pub fn pair_construct_71(
    __return: Ptr<(
        Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
        Value<i32>,
    )>,
    first: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    second: RvalueRef<i32>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write((second.read()));
    };
    return;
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Item>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Item>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<u32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<u32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Ptr<i32>>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Ptr<i32>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Held>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Held>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type IndirectionResult = LvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<i32>, Value<(Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>, Value<i32>)>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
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
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Held {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Held {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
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
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int_ptr___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Held___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_int__std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std___cpp2rust_key_of_map_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int____std_less_int___std_allocator_std_pair_const_int__std_pair_std_unique_ptr_Noncopy__std_default_delete_Noncopy____int_____true_::copy_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_Nested__std_default_delete_Nested__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Nested__std_default_delete_Nested__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Noncopy__std_default_delete_Noncopy__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = made_93.with(|_| ());
    let _ = visits_94.with(|_| ());
    let _ = temporary_calls_97.with(|_| ());
    let _ = global_values_100.with(|_| ());
    let _ = global_key_101.with(|_| ());
    let _ = conditional_key_102.with(|_| ());
    let _ = owned_key_103.with(|_| ());
    let _ = global_a_104.with(|_| ());
    let _ = global_b_105.with(|_| ());
    let _ = global_choose_106.with(|_| ());
    let _ = global_temporary_107.with(|_| ());
    let _ = global_conditional_108.with(|_| ());
    let _ = global_owned_109.with(|_| ());
}
