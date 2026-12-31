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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<RefItem>);
    type Pointer = Ptr<(Value<i32>, Value<RefItem>)>;
    type Reference = LvalueRef<(Value<i32>, Value<RefItem>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<RefItem>);
    type Pointer = Ptr<(Value<i32>, Value<RefItem>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<RefItem>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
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
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_1(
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
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Item>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_2(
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<Item>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_3(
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
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
    args_4: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__RefItem__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__::constructor_2_1(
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
pub fn __cpp2rust_new_node_7(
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
pub fn __cpp2rust_new_node_8(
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
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Item>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_4(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    args: RvalueRef<(Value<i32>, Value<Item>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Item__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_5(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<RefItem>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__RefItem__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
    args: RvalueRef<(Value<i32>, Value<RefItem>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__RefItem__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Item__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_16(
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
pub fn __cpp2rust_copied_17(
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
pub fn __cpp2rust_copied_18(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<RefItem>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_19(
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
pub fn __cpp2rust_same_allocator_20(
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
pub fn __cpp2rust_same_allocator_21(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_22(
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
pub fn __cpp2rust_takes_memory_23(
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
pub fn __cpp2rust_takes_memory_24(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Item>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Item>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<RefItem>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<RefItem>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Item>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Item>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_30(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<RefItem>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<RefItem>)>>>,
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
pub struct std___cpp2rust_key_of_map_int__RefItem_ {}
impl std___cpp2rust_key_of_map_int__RefItem_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<RefItem>)>>) -> LvalueRef<Const<i32>> {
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Item__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Item>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<RefItem>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<RefItem>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<RefItem>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_15 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<RefItem>)>>::null() , } } } }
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >::default() , } } } }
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
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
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
    pub fn constructor_1_4(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Item>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_1_5(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Item>)>) {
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
        args: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Item::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                (args.read()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Item>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Item::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                LvalueRef::bind((args).clone()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Item>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Item::constructor_4(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                RvalueRef::bind((args).clone()),
            );
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__Item__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__Item__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<RefItem>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<RefItem>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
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
            RefItem::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                LvalueRef::bind((args_2).clone()),
                (args_3.read()),
            );
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<RefItem>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__RefItem__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__RefItem__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
                    __base
                ),
            )
        })
    }
}
pub fn __cpp2rust_tree_next_31(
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
pub fn __cpp2rust_tree_previous_32(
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
pub fn __cpp2rust_tree_replace_33(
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
pub fn __cpp2rust_tree_rotate_left_34(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_33((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_35(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_33((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_36(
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
                ({ __cpp2rust_tree_rotate_left_34((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_35((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_35((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_34((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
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
        let __rhs = ({ __cpp2rust_tree_next_31(this.with(|__s| __s.__link_.clone())) });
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
        let __rhs = ({ __cpp2rust_tree_next_31(this.with(|__s| __s.__link_.clone())) });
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
        let __rhs = ({ __cpp2rust_tree_next_31(this.with(|__s| __s.__link_.clone())) });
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
        let __rhs = ({ __cpp2rust_tree_next_31(this.with(|__s| __s.__link_.clone())) });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<RefItem>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<RefItem>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_31(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_31(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<RefItem>);
    type Pointer = Ptr<(Value<i32>, Value<RefItem>)>;
    type Reference = LvalueRef<(Value<i32>, Value<RefItem>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<RefItem>);
    type Pointer = Ptr<(Value<i32>, Value<RefItem>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<RefItem>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>>,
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
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_16 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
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
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_38 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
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
} previous = ( { __cpp2rust_tree_previous_32 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_36 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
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
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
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
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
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
} fn __find_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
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
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_17 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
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
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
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
} previous = ( { __cpp2rust_tree_previous_32 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_36 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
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
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_5: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_5, ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_5.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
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
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<Item >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<Item >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_Item__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Item>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_Item_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Item>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__Item__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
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
( { __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<RefItem>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_40 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__new_75_struct_std_pair_const_int__struct_RefItem_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__RefItem__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_32 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_36 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_8, ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__RefItem__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__new_75_const_struct_std_pair_const_int__struct_RefItem__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__RefItem__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_RefItem__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<RefItem>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_RefItem_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<RefItem>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__RefItem__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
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
            temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(((*((*temporary!(__tmp_10, ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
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
        __return .write ( { temporary!(__tmp_11: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_11 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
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
        __return .write ( { temporary!(__tmp_12: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_12 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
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
        __return .write ( { temporary!(__tmp_13: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_13 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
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
    pub fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_struct_Item_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Item>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_struct_Item_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_struct_Item(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Item>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_struct_Item ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_14: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_14 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_struct_Item_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Item>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_15: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_15 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_struct_Item(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Item>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_16: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_16 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__RefItem__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__RefItem__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_> for std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ {  fn upcast(__p: Ptr< std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___> for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ > ) -> Ptr< std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___>(offset_of_field!(std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___, __base))) } }
impl std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>,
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
            std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::__try_emplace_12_const_int_ref_int_ref_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>,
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
            std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_17: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_17 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
libcc2rs::shared_static!(
    pub static calls_41: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static made_42: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static copies_43: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static moves_44: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        (*made_42.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<Item>>) {
        let other = other.const_cast();
        field!(this, value).write(other.with(|__s| __s.value));
        (*copies_43.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<Item>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        (*moves_44.with(Value::clone).borrow_mut()).prefix_inc();
        field!(other, value).write(-1_i32);
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn argument_45(item: LvalueRef<Item>) -> LvalueRef<Item> {
    let item = item.as_pointer();
    (*calls_41.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((item).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct RefItem {
    #[offset(0)]
    pub value: i32,
}
impl RefItem {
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
        (*made_42.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for RefItem {
    fn default() -> Self {
        { RefItem { value: 0 } }
    }
}
pub fn reference_46(counter: LvalueRef<i32>) -> LvalueRef<i32> {
    let counter = counter.as_pointer();
    (*calls_41.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((counter).clone());
}
libcc2rs::shared_static!(
    pub static global_map_47: Value<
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
                global_map_47.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    pub static global_key_48: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static global_counter_49: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static seed_50: Value<i32> = Rc::new(RefCell::new({
        (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(global_map_47.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( global_key_48.with(|v| v.as_pointer()) ) , ) } ) ).as_pointer() .write( 10 ) ;
        0
    }));
);
libcc2rs::shared_static!(
    pub static global_hit_51: Value<(
        Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __v: Value<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(global_map_47.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( global_key_48.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( { let __tmp_18 = global_counter_49.with(|v| v.as_pointer()) ; __tmp_18.with_mut(|__v| { __v.prefix_inc(); }); __tmp_18 } ) , )
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = (global_counter_49.with(|rc| *rc.borrow()) == 1)
        && (!(*(*global_hit_51.with(Value::clone).borrow()).1.borrow()))
        && ((*(*({
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind({ (*global_hit_51.with(Value::clone).borrow()).0.as_pointer() }),
            )
        })
        .upgrade()
        .deref())
        .1
        .borrow())
            == 10);
    let mut rows: i32 = 0;
    {
        let mut subset: i32 = 0;
        'loop_: while (subset < 8) {
            'for_body: {
                {
                    let key: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*key.borrow()) < 3) {
                        'for_body: {
                            {
                                let mut initial: i32 = 0;
                                'loop_: while (initial < 3) {
                                    'for_body: {
                                        {
                                            let mut post: i32 = 0;
                                            'loop_: while (post < 2) {
                                                'for_body: {
                                                    object!(m, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                                                    let mut size: i32 = 0;
                                                    {
                                                        let k: Value<i32> =
                                                            Rc::new(RefCell::new(0));
                                                        'loop_: while ((*k.borrow()) < 3) {
                                                            'for_body: {
                                                                if ((subset & (1 << (*k.borrow())))
                                                                    != 0)
                                                                {
                                                                    let __rhs =
                                                                        (10 + (*k.borrow()));
                                                                    (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer() .write( __rhs ) ;
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            (*k.borrow_mut()).prefix_inc();
                                                        }
                                                    }
                                                    let counter: Value<i32> =
                                                        Rc::new(RefCell::new(initial));
                                                    object!(result, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) ), |result| { temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));if ( post != 0 ) { ( { temporary!(__tmp_19 = Rc::new(RefCell::new((*counter.borrow_mut()) . postfix_inc () ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(m .as_pointer() ) , result.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) ;
} else { ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(m .as_pointer() ) , result.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( { let __tmp_20 = counter .as_pointer() ; __tmp_20.with_mut(|__v| { __v.prefix_inc(); }); __tmp_20 } ) , ) } ) ;
}  });
                                                    let mut hit: bool =
                                                        ((subset & (1 << (*key.borrow()))) != 0);
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*counter.borrow())
                                                                == (initial + 1))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & ((((*(*result.borrow()).1.borrow())
                                                                as i32)
                                                                == (!(hit) as i32))
                                                                as i32))
                                                            != 0
                                                    };
                                                    let mut found: bool = {
                                                        temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                        ({
                                                            temporary!(
                                                                __tmp_21 = Rc::new(RefCell::new(
                                                                    ({
                                                                        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( key .as_pointer() ) , )
                                                                    })
                                                                ))
                                                            );
                                                            operator_eq_37(
                                                                LvalueRef::bind({
                                                                    (*result.borrow())
                                                                        .0
                                                                        .as_pointer()
                                                                }),
                                                                LvalueRef::bind(
                                                                    __tmp_21.as_pointer(),
                                                                ),
                                                            )
                                                        })
                                                    };
                                                    ok = { ((ok as i32) & (found as i32)) != 0 };
                                                    ok = {
                                                        ( ( ok as i32 ) & ( ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind({ ((*result.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).0.borrow()) == (*key.borrow()) ) ) as i32 ) ) != 0
                                                    };
                                                    ok = {
                                                        ( ( ok as i32 ) & ( ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind({ ((*result.borrow()) ).0 .as_pointer()  }) , ) } ) .upgrade().deref() ) ).1.borrow()) == ( if hit { ( 10 + (*key.borrow()) ) } else { ( initial + ( ! ( ( post != 0 ) ) as i32 ) ) } ) ) ) as i32 ) ) != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & ((({
                                                                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                                                            }) == ((size + (!(hit) as i32))
                                                                as usize))
                                                                as i32))
                                                            != 0
                                                    };
                                                    rows.prefix_inc();
                                                }
                                                post.prefix_inc();
                                            }
                                        }
                                    }
                                    initial.prefix_inc();
                                }
                            }
                        }
                        (*key.borrow_mut()).prefix_inc();
                    }
                }
            }
            subset.prefix_inc();
        }
    }
    object!(
        items,
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::constructor_1(
        )
    );
    let key: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_22 = Rc::new(RefCell::new(10)));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int ( LvalueRef::bind(items .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , )
            });
        }
    };
    object!(source, Item::constructor_2(20));
    made_42.with(|rc| {
        *rc.borrow_mut() = {
            copies_43.with(|rc| {
                *rc.borrow_mut() = {
                    moves_44.with(|rc| *rc.borrow_mut() = 0);
                    moves_44.with(|rc| *rc.borrow())
                }
            });
            copies_43.with(|rc| *rc.borrow())
        }
    });
    object!(
        hit,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |hit| ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item_ref ( LvalueRef::bind(items .as_pointer() ) , hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( (( { argument_45 ( LvalueRef ::bind ( source .as_pointer() ) , ) } ) ).as_pointer() ) , )
        })
    );
    ok = {
        ((ok as i32)
            & (((calls_41.with(|rc| *rc.borrow()) == 1)
                && (made_42.with(|rc| *rc.borrow()) == 0)
                && (copies_43.with(|rc| *rc.borrow()) == 0)
                && (moves_44.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((!(*(*hit.borrow()).1.borrow()))
                && (({
                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                        LvalueRef::bind({ (*hit.borrow()).0.as_pointer() }),
                    )
                })
                .with(|__s| (*(__s).1.borrow()).value)
                    == 10)) as i32))
            != 0
    };
    object!(
        move_hit,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |move_hit| ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(items .as_pointer() ) , move_hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( (( { argument_45 ( LvalueRef ::bind ( source .as_pointer() ) , ) } ) ).as_pointer() ) , )
        })
    );
    ok = {
        ((ok as i32)
            & (((calls_41.with(|rc| *rc.borrow()) == 2)
                && (made_42.with(|rc| *rc.borrow()) == 0)
                && (copies_43.with(|rc| *rc.borrow()) == 0)
                && (moves_44.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((!(*(*move_hit.borrow()).1.borrow())) && ({ (*source.borrow()).value } == 20))
                as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    object!(
        copied,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |copied| ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item_ref ( LvalueRef::bind(items .as_pointer() ) , copied.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( (( { argument_45 ( LvalueRef ::bind ( source .as_pointer() ) , ) } ) ).as_pointer() ) , )
        })
    );
    ok = {
        ((ok as i32)
            & (((calls_41.with(|rc| *rc.borrow()) == 3)
                && (made_42.with(|rc| *rc.borrow()) == 0)
                && (copies_43.with(|rc| *rc.borrow()) == 1)
                && (moves_44.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((*(*copied.borrow()).1.borrow())
                && (({
                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                        LvalueRef::bind({ (*copied.borrow()).0.as_pointer() }),
                    )
                })
                .with(|__s| (*(__s).1.borrow()).value)
                    == 20)) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    object!(
        moved,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |moved| ({
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(items .as_pointer() ) , moved.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( (( { argument_45 ( LvalueRef ::bind ( source .as_pointer() ) , ) } ) ).as_pointer() ) , )
        })
    );
    ok = {
        ((ok as i32)
            & (((calls_41.with(|rc| *rc.borrow()) == 4)
                && (made_42.with(|rc| *rc.borrow()) == 0)
                && (copies_43.with(|rc| *rc.borrow()) == 1)
                && (moves_44.with(|rc| *rc.borrow()) == 1)) as i32))
            != 0
    };
    ok =
        {
            ((ok as i32)
                & (((*(*moved.borrow()).1.borrow()) && (({
                    std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                        LvalueRef::bind({ (*moved.borrow()).0.as_pointer() }),
                    )
                })
                .with(|__s| (*(__s).1.borrow()).value)
                    == 20) && ({ (*source.borrow()).value } == -1_i32)) as i32))
                != 0
        };
    object!(refs, std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::constructor_1());
    (*key.borrow_mut()) = 0;
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_23 = Rc::new(RefCell::new(5)));
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::try_emplace_8_int_ref_int ( LvalueRef::bind(refs .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( counter .as_pointer() ) , RvalueRef ::bind ( __tmp_23.as_pointer() ) , )
            });
        }
    };
    made_42.with(|rc| *rc.borrow_mut() = 0);
    object!(
        ref_hit,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>,
                Value<bool>
            )
        ),
        |ref_hit| {
            temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_24 = Rc::new(RefCell::new(2)));
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::try_emplace_8_int_ref_int ( LvalueRef::bind(refs .as_pointer() ) , ref_hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( (( { reference_46 ( LvalueRef ::bind ( counter .as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , )
            })
        }
    );
    ok = {
        ((ok as i32)
            & (((calls_41.with(|rc| *rc.borrow()) == 5)
                && ((*counter.borrow()) == 5)
                && (made_42.with(|rc| *rc.borrow()) == 0)
                && (!(*(*ref_hit.borrow()).1.borrow()))) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    object!(
        ref_new,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>,
                Value<bool>
            )
        ),
        |ref_new| {
            temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_25 = Rc::new(RefCell::new(2)));
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::try_emplace_8_int_ref_int ( LvalueRef::bind(refs .as_pointer() ) , ref_new.clone() , LvalueRef ::bind ( key .as_pointer() ) , LvalueRef ::bind ( (( { reference_46 ( LvalueRef ::bind ( counter .as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , )
            })
        }
    );
    ok = {
        ((ok as i32)
            & (((calls_41.with(|rc| *rc.borrow()) == 6)
                && ((*counter.borrow()) == 7)
                && (made_42.with(|rc| *rc.borrow()) == 1)
                && (*(*ref_new.borrow()).1.borrow())) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((({
                std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::operator_arrow(
                    LvalueRef::bind({ (*ref_hit.borrow()).0.as_pointer() }),
                )
            })
            .with(|__s| (*(__s).1.borrow()).value)
                == 5) && (({
                std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::operator_arrow(
                    LvalueRef::bind({ (*ref_new.borrow()).0.as_pointer() }),
                )
            })
            .with(|__s| (*(__s).1.borrow()).value)
                == 7)) as i32))
            != 0
    };
    (*key.borrow_mut()) = 0;
    made_42.with(|rc| {
        *rc.borrow_mut() = {
            copies_43.with(|rc| {
                *rc.borrow_mut() = {
                    moves_44.with(|rc| *rc.borrow_mut() = 0);
                    moves_44.with(|rc| *rc.borrow())
                }
            });
            copies_43.with(|rc| *rc.borrow())
        }
    });
    object!(
        temporary_hit,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |temporary_hit| {
            temporary!(__tmp_26: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_26, Item::constructor_2(__tmp_26.as_pointer(), 30));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(items .as_pointer() ) , temporary_hit.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( __tmp_26.as_pointer() ) , )
            })
        }
    );
    ok = {
        ((ok as i32)
            & (((made_42.with(|rc| *rc.borrow()) == 1)
                && (copies_43.with(|rc| *rc.borrow()) == 0)
                && (moves_44.with(|rc| *rc.borrow()) == 0)
                && (!(*(*temporary_hit.borrow()).1.borrow()))) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    (*key.borrow_mut()).prefix_inc();
    (*key.borrow_mut()).prefix_inc();
    object!(
        temporary_new,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>,
                Value<bool>
            )
        ),
        |temporary_new| {
            temporary!(__tmp_27: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_27, Item::constructor_2(__tmp_27.as_pointer(), 40));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(items .as_pointer() ) , temporary_new.clone() , LvalueRef ::bind ( key .as_pointer() ) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , )
            })
        }
    );
    ok = {
        ((ok as i32)
            & (((made_42.with(|rc| *rc.borrow()) == 2)
                && (copies_43.with(|rc| *rc.borrow()) == 0)
                && (moves_44.with(|rc| *rc.borrow()) == 1)
                && (*(*temporary_new.borrow()).1.borrow())) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                    LvalueRef::bind({ (*temporary_new.borrow()).0.as_pointer() }),
                )
            })
            .with(|__s| (*(__s).1.borrow()).value)
                == 40) as i32))
            != 0
    };
    printf!(
        b"%d %d %d %d %d\n",
        rows,
        calls_41.with(|rc| *rc.borrow()),
        made_42.with(|rc| *rc.borrow()),
        copies_43.with(|rc| *rc.borrow()),
        moves_44.with(|rc| *rc.borrow())
    );
    return if ok { 0 } else { 1 };
}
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<RefItem>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<RefItem>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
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
        Item::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Item::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for RefItem {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for RefItem {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = calls_41.with(|_| ());
    let _ = made_42.with(|_| ());
    let _ = copies_43.with(|_| ());
    let _ = moves_44.with(|_| ());
    let _ = global_map_47.with(|_| ());
    let _ = global_key_48.with(|_| ());
    let _ = global_counter_49.with(|_| ());
    let _ = seed_50.with(|_| ());
    let _ = global_hit_51.with(|_| ());
}
