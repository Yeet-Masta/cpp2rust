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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<T>);
    type Pointer = Ptr<(Value<i32>, Value<T>)>;
    type Reference = LvalueRef<(Value<i32>, Value<T>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<T>);
    type Pointer = Ptr<(Value<i32>, Value<T>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<T>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<T>, Value<i32>);
    type Pointer = Ptr<(Value<T>, Value<i32>)>;
    type Reference = LvalueRef<(Value<T>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<T>, Value<i32>);
    type Pointer = Ptr<(Value<T>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<T>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<std_shared_ptr_T_>) ; type Pointer = Ptr< (Value<i32>, Value<std_shared_ptr_T_>) > ; type Reference = LvalueRef<(Value<i32>, Value<std_shared_ptr_T_>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<std_shared_ptr_T_>) ; type Pointer = Ptr< (Value<i32>, Value<std_shared_ptr_T_>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_less_T_ {}
impl std_less_T_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<T>>,
        b: LvalueRef<Const<T>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__T__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__T__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_2_2(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<T>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__T__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<T>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_T__int__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<T>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_T__int__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_2_2(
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    args: RvalueRef<(Value<i32>, Value<T>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__T__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<T>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_T__int__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    args: RvalueRef<(Value<T>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_T__int__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
    args: RvalueRef<(Value<i32>, Value<std_shared_ptr_T_>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__>,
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
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__>,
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>,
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
pub fn __cpp2rust_copied_15(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<T>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_16(
    __return: Ptr<CxxAllocator<(Value<T>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_17(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_19(
    a: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_22(
    a: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_23(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<T>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<T>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Value<T>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<T>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>>,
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
pub struct std___cpp2rust_key_of_map_int__T_ {}
impl std___cpp2rust_key_of_map_int__T_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<T>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_T__int_ {}
impl std___cpp2rust_key_of_map_T__int_ {
    pub fn key(value: LvalueRef<Const<(Value<T>, Value<i32>)>>) -> LvalueRef<Const<T>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_shared_ptr_T__ {}
impl std___cpp2rust_key_of_map_int__std_shared_ptr_T__ {
    pub fn key(
        value: LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>>,
    ) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<T>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<T>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<T>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<T>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<T>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<T>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<T>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<T>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<T>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<T>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            T::constructor_1((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()), 0);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            T::constructor_1(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                (args.read()),
            );
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__T__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<T>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__T__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__T__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__T__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__T__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__T__>>,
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__T__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<T>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<T>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<T>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            T::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                RvalueRef::bind((key).clone()),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<T>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            T::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                LvalueRef::bind((key).clone()),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_T__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<T>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_T__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_T__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_T__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_T__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_T__int__>>,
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_T__int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<i32>, Value<std_shared_ptr_T_>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write(<std_shared_ptr_T_>::default());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(56)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(24)]
    pub value: (Value<i32>, Value<std_shared_ptr_T_>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>>,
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_30(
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
pub fn __cpp2rust_tree_previous_31(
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
pub fn __cpp2rust_tree_replace_32(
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
pub fn __cpp2rust_tree_rotate_left_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_32((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_34(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_32((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_35(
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
                ({ __cpp2rust_tree_rotate_left_33((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_34((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_34((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_33((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
pub fn __cpp2rust_tree_is_black_36(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(link.with(|__s| __s.red)));
}
pub fn __cpp2rust_tree_erase_37(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if ({ (link).clone() } == { header.with(|__s| __s.left.clone()) }) {
        let __rhs = if ({ header.with(|__s| __s.left.clone()) } == {
            header.with(|__s| __s.right.clone())
        }) {
            (header).clone()
        } else {
            ({ __cpp2rust_tree_next_30((link).clone()) })
        };
        field!(header, left).write(__rhs);
        if ({ header.with(|__s| __s.left.clone()) } == { (header).clone() }) {
            field!(header, right).write((header).clone());
        }
    } else if ({ (link).clone() } == { header.with(|__s| __s.right.clone()) }) {
        let __rhs = ({ __cpp2rust_tree_previous_31((link).clone()) });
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
        ({ __cpp2rust_tree_replace_32((header).clone(), (link).clone(), (child).clone()) });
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
            ({ __cpp2rust_tree_replace_32((header).clone(), (next).clone(), (child).clone()) });
            field!(next, right).write(link.with(|__s| __s.right.clone()));
            field!(next.with(|__s| __s.right.clone()), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_32((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(link.with(|__s| __s.left.clone()));
        field!(next.with(|__s| __s.left.clone()), parent).write((next).clone());
        field!(next, red).write(link.with(|__s| __s.red));
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { header.with(|__s| __s.parent.clone()) })
        && ({ __cpp2rust_tree_is_black_36((child).clone()) })
    {
        if ({ (child).clone() } == { parent.with(|__s| __s.left.clone()) }) {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.right.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_left_33((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            if ({ __cpp2rust_tree_is_black_36(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_36(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_36(sibling.with(|__s| __s.right.clone())) }) {
                field!(sibling.with(|__s| __s.left.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_right_34((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.right.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_left_33((header).clone(), (parent).clone()) });
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.left.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_right_34((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            if ({ __cpp2rust_tree_is_black_36(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_36(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_36(sibling.with(|__s| __s.left.clone())) }) {
                field!(sibling.with(|__s| __s.right.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_left_33((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.left.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_right_34((header).clone(), (parent).clone()) });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<T>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<T>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<T>);
    type Pointer = Ptr<(Value<i32>, Value<T>)>;
    type Reference = LvalueRef<(Value<i32>, Value<T>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<T>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<T>);
    type Pointer = Ptr<(Value<i32>, Value<T>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<T>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<T>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<T>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<T>, Value<i32>);
    type Pointer = Ptr<(Value<T>, Value<i32>)>;
    type Reference = LvalueRef<(Value<T>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<T>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<T>, Value<i32>);
    type Pointer = Ptr<(Value<T>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<T>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<i32>, Value<std_shared_ptr_T_>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<i32>, Value<std_shared_ptr_T_>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<std_shared_ptr_T_>);
    type Pointer = Ptr<(Value<i32>, Value<std_shared_ptr_T_>)>;
    type Reference = LvalueRef<(Value<i32>, Value<std_shared_ptr_T_>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_30(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<std_shared_ptr_T_>);
    type Pointer = Ptr<(Value<i32>, Value<std_shared_ptr_T_>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_>>,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_41(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_42(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_43(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_44(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_45(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_46(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<T>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_30 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_38 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_38 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_41 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(__tmp_2.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>) ), |range| ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_47 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_37 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_44 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_struct_std_pair_const_int__struct_T_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_31 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_35 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_const_struct_std_pair_const_int__struct_T__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__T__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__T__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_T__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<T>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_T_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<T>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__T__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_T_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<T>, Value<i32>)>,
}
impl std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_T_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_16 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_30 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_39 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_39 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_42 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_9, std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(__tmp_9.as_pointer(), LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<T >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>) ), |range| ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::erase_47 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<T >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__lower_bound_79_struct_T ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<T >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__upper_bound_80_struct_T ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>) > , key: LvalueRef<Const<T >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_37 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_11 = Rc::new(RefCell::new(( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_45 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_struct_std_pair_const_struct_T__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<T >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<T >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_T_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_31 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_T_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_T_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_35 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_13: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_13, ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_13.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_const_struct_std_pair_const_struct_T__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_T__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_T__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_struct_T ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<T >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_struct_T_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<T >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_struct_T__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<T>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_struct_T__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<T>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_T__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_struct_T ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<T >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_T_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_struct_T ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<T >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_T_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<std_shared_ptr_T_>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_17 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_30 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_14 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_14.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_15 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_43 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_16, std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(__tmp_16.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>) ), |range| ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::erase_47 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_37 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_18 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_46 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_18.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__new_75_struct_std_pair_const_int__class_std_shared_ptr_struct_T___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_31 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_35 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_20: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_20, ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_20.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__new_75_const_struct_std_pair_const_int__class_std_shared_ptr_struct_T____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_shared_ptr_struct_T____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_shared_ptr_struct_T___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<std_shared_ptr_T_>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__T__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__T__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_> for std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ {  fn upcast(__p: Ptr< std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___> for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ > ) -> Ptr< std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___>(offset_of_field!(std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___, __base))) } }
impl std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_22: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(((*((*temporary!(__tmp_22, ( { std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_22.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        ({
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::__try_emplace_12_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        ({
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::__try_emplace_12_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_23: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_23 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_23.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_24: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_24 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_T__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_T_,
}
impl std_map_T__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ , }
impl Upcast<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_> for std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ {  fn upcast(__p: Ptr< std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ > ) -> Ptr< std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___> for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ > ) -> Ptr< std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___>(offset_of_field!(std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___, __base))) } }
impl std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<T>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_26: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(((*((*temporary!(__tmp_26, ( { std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_26.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<T>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_28: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(((*((*temporary!(__tmp_28, ( { std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_28.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<T>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::__try_emplace_12_const_struct_T_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<T>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::__try_emplace_12_struct_T ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_struct_T(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<T>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_29: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_29 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_struct_std___cpp2rust_mapped_struct_T ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
    fn __try_emplace_12_const_struct_T_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<T>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_30: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_30 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_struct_std___cpp2rust_mapped_const_struct_T_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_30.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_shared_ptr_T___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_shared_ptr_T___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_> for std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ {  fn upcast(__p: Ptr< std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____> for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ > ) -> Ptr< std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____>(offset_of_field!(std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____, __base))) } }
impl std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<std_shared_ptr_T_ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_32: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_31: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(((*((*temporary!(__tmp_32, ( { std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_32.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_33: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_33 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
impl std_shared_ptr_T_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<T>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_T_::__new_block_39_struct_T((p).clone(), FalseType) }));
        ({
            std_shared_ptr_T_::__share_this_43_struct_T(LvalueRef::bind(this.clone()), (p).clone())
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_T_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<T>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_T_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_T_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_T_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<T>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    fn __new_block_39_struct_T(mut p: Ptr<T>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_T_ as ZeroInitialization>::zero_init());
                    std___pointer_block_T_::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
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
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_struct_T_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<T>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_T(this: LvalueRef<Self>, mut p: Ptr<T>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_T_::__share_42_struct_T_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_T_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl MoveAssignable for std_shared_ptr_T_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_T_>,
    ) -> LvalueRef<std_shared_ptr_T_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_34: Value<std_shared_ptr_T_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_T_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_34,
                        std_shared_ptr_T_::constructor_11(
                            __tmp_34.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_T_ {
    fn default() -> Self {
        {
            std_shared_ptr_T_ {
                pointer_: Ptr::<T>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_T_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<T>,
}
impl std___pointer_block_T_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_T_>(c"St15__pointer_blockI1TE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_T_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_T_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                    std___pointer_block_T_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_T_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_T_ {
    fn upcast(__p: Ptr<std___pointer_block_T_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_T_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_T_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_T_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_T_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_T_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_T_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_T_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<T>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_T_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_T_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_T_ {}
pub fn make_shared_47(__return: Ptr<std_shared_ptr_T_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<T> = {
        let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
        T::constructor_1(__p.clone(), (args.read()));
        __p
    };
    std_shared_ptr_T_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"T%d ", v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        printf!(b"c%d ", this.with(|__s| __s.v));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        printf!(b"m%d ", this.with(|__s| __s.v));
    }
}
impl CopyAssignable for T {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        printf!(b"=%d ", this.with(|__s| __s.v));
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d ", this.with(|__s| __s.v));
    }
}
pub fn operator_lt_0(a: LvalueRef<Const<T>>, b: LvalueRef<Const<T>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(
            m,
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::constructor_1()
        );
        {
            temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_35 = Rc::new(RefCell::new(1)));
                std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , )
            })
        };
        printf!(b"| ");
        {
            temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_36 = Rc::new(RefCell::new(2)));
                    temporary!(__tmp_37 = Rc::new(RefCell::new(20)));
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::emplace_7_int_int_0 ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_36.as_pointer() ) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , )
                });
            }
        };
        printf!(b"| ");
        {
            temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_38 = Rc::new(RefCell::new(2)));
                    temporary!(__tmp_39 = Rc::new(RefCell::new(21)));
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::emplace_7_int_int_0 ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_38.as_pointer() ) , RvalueRef ::bind ( __tmp_39.as_pointer() ) , )
                });
            }
        };
        printf!(b"| ");
        {
            temporary!(__tmp_40: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_40 = Rc::new(RefCell::new(1)));
                std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_40.as_pointer() ) , )
            })
        };
        printf!(b"| ");
        {
            temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_41 = Rc::new(RefCell::new(3)));
                    temporary!(__tmp_42 = Rc::new(RefCell::new(30)));
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::try_emplace_9_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_41.as_pointer() ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , )
                });
            }
        };
        printf!(b"| ");
        {
            temporary!(__tmp_43: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(
                    Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_43 = Rc::new(RefCell::new(3)));
                    temporary!(__tmp_44 = Rc::new(RefCell::new(31)));
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::try_emplace_9_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_43.as_pointer() ) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , )
                });
            }
        };
        printf!(b"| ");
        {
            temporary!(__tmp_45: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_46 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , )
            })
        };
        printf!(b"| ");
        ({
            std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        });
        printf!(b"| ");
        {
            temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            field!((( { temporary!(__tmp_46 = Rc::new(RefCell::new(7 ))); std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , ) } ) ).as_pointer(), v) .write( 7 )
        };
        {
            temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            field!((( { temporary!(__tmp_47 = Rc::new(RefCell::new(8 ))); std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_47.as_pointer() ) , ) } ) ).as_pointer(), v) .write( 8 )
        };
        object!(
            n,
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::constructor_3(
                LvalueRef::bind(m.as_pointer())
            )
        );
        printf!(b"| ");
        object!(
            o,
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::constructor_4(
                RvalueRef::bind(n.as_pointer())
            )
        );
        printf!(b"| ");
    }
    printf!(b"\n");
    {
        object!(
            m,
            std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::constructor_1()
        );
        {
            temporary!(__tmp_48: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_48, T::constructor_1(__tmp_48.as_pointer(), 1 ) ); std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_48.as_pointer() ) , ) } ) ).as_pointer() .write( 2 )
        };
        printf!(b"| ");
        object!(k, T::constructor_1(5));
        ({
            std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::operator_index_3(
                LvalueRef::bind(m.as_pointer()),
                LvalueRef::bind(k.as_pointer()),
            )
        })
        .as_pointer()
        .write(1);
        printf!(b"| ");
        ({
            std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( k .as_pointer() ) , )
        });
        printf!(b"| ");
    }
    printf!(b"\n");
    {
        object!(m, std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____::constructor_1());
        {
            temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_49: Value<std_shared_ptr_T_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_49,
                    ({
                        temporary!(__tmp_50 = Rc::new(RefCell::new(4)));
                        make_shared_47(
                            __tmp_49.as_pointer(),
                            RvalueRef::bind(__tmp_50.as_pointer()),
                        )
                    })
                );
                assign!(*(( { temporary!(__tmp_51 = Rc::new(RefCell::new(1 ))); std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_49))
            })
        };
        {
            temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_52: Value<std_shared_ptr_T_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_52,
                    ({
                        temporary!(__tmp_53 = Rc::new(RefCell::new(5)));
                        make_shared_47(
                            __tmp_52.as_pointer(),
                            RvalueRef::bind(__tmp_53.as_pointer()),
                        )
                    })
                );
                assign!(*(( { temporary!(__tmp_54 = Rc::new(RefCell::new(2 ))); std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_52))
            })
        };
        {
            temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_55 = Rc::new(RefCell::new(1)));
                std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_55.as_pointer() ) , )
            })
        };
        printf!(b"| ");
    }
    printf!(b"\n");
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<T>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<T>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    type IndirectionResult = LvalueRef<(Value<T>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<T>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<std_shared_ptr_T_>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<std_shared_ptr_T_>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for T {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        T::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for T {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        T::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for T {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        T::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_T_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_T_::constructor_9(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_T_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_T_::constructor_11(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<T>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<T>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<T>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<T>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<std_shared_ptr_T_>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_T_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_T_::copy_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
