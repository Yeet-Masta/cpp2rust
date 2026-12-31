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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, RefItem);
    type Pointer = *mut (i32, RefItem);
    type Reference = LvalueRef<(i32, RefItem)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, RefItem);
    type Pointer = *const (i32, RefItem);
    type Reference = LvalueRef<Const<(i32, RefItem)>>;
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_3(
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
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_1(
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
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<Item>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut Item);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_2(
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: RvalueRef<Item>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Item)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut Item);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__Item__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_2_3(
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
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i32>,
    args_4: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__::constructor_2_1(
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
pub unsafe fn __cpp2rust_new_node_7(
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
pub unsafe fn __cpp2rust_new_node_8(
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
pub unsafe fn __cpp2rust_new_node_9(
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
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_4(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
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
            std___cpp2rust_tree_node_std_pair_const_int__Item__::constructor_1_5(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
    args: LvalueRef<Const<(i32, RefItem)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    let args = (args.as_ptr() as *const (i32, RefItem));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
    args: RvalueRef<(i32, RefItem)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    let args = (args.as_ptr() as *mut (i32, RefItem));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__RefItem__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_13(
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
pub unsafe fn __cpp2rust_delete_14(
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
pub unsafe fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_16(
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
pub unsafe fn __cpp2rust_copied_17(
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
pub unsafe fn __cpp2rust_copied_18(
    __return: *mut CxxAllocator<(i32, RefItem)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_19(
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
pub unsafe fn __cpp2rust_same_allocator_20(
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
pub unsafe fn __cpp2rust_same_allocator_21(
    a: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_22(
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
pub unsafe fn __cpp2rust_takes_memory_23(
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
pub unsafe fn __cpp2rust_takes_memory_24(
    a: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<(i32, Item)>>,
    other: LvalueRef<CxxAllocator<(i32, Item)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Item)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, Item)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_27(
    allocator: LvalueRef<CxxAllocator<(i32, RefItem)>>,
    other: LvalueRef<CxxAllocator<(i32, RefItem)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, RefItem)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, RefItem)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(i32, Item)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Item)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Item)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, Item)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_30(
    allocator: LvalueRef<CxxAllocator<(i32, RefItem)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, RefItem)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, RefItem)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, RefItem)>);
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
pub struct std___cpp2rust_key_of_map_int__RefItem_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__RefItem_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, RefItem)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, RefItem));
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, Item)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Item____std_pair_const_int__Item___std_allocator_std_pair_const_int__Item___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
    pub __allocator_: *mut CxxAllocator<(i32, RefItem)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, RefItem)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, RefItem)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__  = ( * this ) . __node_ ; __cpp2rust_delete_15 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__RefItem____std_pair_const_int__RefItem___std_allocator_std_pair_const_int__RefItem___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: LvalueRef<Const<(i32, Item)>>) {
        let args = (args.as_ptr() as *const (i32, Item));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: RvalueRef<(i32, Item)>) {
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
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Item::constructor_2(&raw mut (*&raw mut (*this).value).1, (*args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Item>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Item);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Item::constructor_3(&raw mut (*&raw mut (*this).value).1, LvalueRef::bind(args));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Item>,
    ) {
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Item);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            Item::constructor_4(&raw mut (*&raw mut (*this).value).1, RvalueRef::bind(args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
impl std___cpp2rust_tree_node_std_pair_const_int__Item__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__Item__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_int__Item__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__Item__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__Item__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, RefItem)>>) {
        let args = (args.as_ptr() as *const (i32, RefItem));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, RefItem)>) {
        let args = (args.as_ptr() as *mut (i32, RefItem));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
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
            RefItem::constructor_2(
                &raw mut (*&raw mut (*this).value).1,
                LvalueRef::bind(args_2),
                (*args_3),
            );
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, RefItem),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__RefItem__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__)
    }
}
pub unsafe fn __cpp2rust_tree_next_31(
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
pub unsafe fn __cpp2rust_tree_previous_32(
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
pub unsafe fn __cpp2rust_tree_replace_33(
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
pub unsafe fn __cpp2rust_tree_rotate_left_34(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_33(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_35(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_33(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_36(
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
                __cpp2rust_tree_rotate_left_34(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_35(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_35(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_34(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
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
        (*this).__link_ = __cpp2rust_tree_next_31((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_31((*this).__link_);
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
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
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
        (*this).__link_ = __cpp2rust_tree_next_31((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_31((*this).__link_);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, RefItem)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, RefItem) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__RefItem__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__))
            .value as *mut (i32, RefItem));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
        (*this).__link_ = __cpp2rust_tree_next_31((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_31((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, RefItem);
    type Pointer = *mut (i32, RefItem);
    type Reference = LvalueRef<(i32, RefItem)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, RefItem);
    type Pointer = *const (i32, RefItem);
    type Reference = LvalueRef<Const<(i32, RefItem)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_>>,
) -> bool {
    let a =
        (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
    let b =
        (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_);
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
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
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
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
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
} previous = __cpp2rust_tree_previous_32 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_36 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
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
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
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
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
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
( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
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
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_17 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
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
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); if ( { let _a: *const CxxAllocator<(i32, Item)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Item)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_  = & position ; temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_3 ) , ) } ) } { 'for_body: { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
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
} previous = __cpp2rust_tree_previous_32 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__Item_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_36 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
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
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__Item___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); { return { temporary!(__tmp_5: (std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_5, std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_5 , node , ) ) ) ).0 } ;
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
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<Item >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut Item ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: RvalueRef<Item >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut Item ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_Item__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Item) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args = (args.as_ptr() as *const (i32, Item) ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_Item_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Item) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__Item__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let args = (args.as_ptr() as *mut (i32, Item) ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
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
( { let _allocator: *mut CxxAllocator<(i32, Item)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Item)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, Item)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Item)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, Item)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Item)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, RefItem)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_18 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); __cpp2rust_delete_15 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); if ( { let _a: *const CxxAllocator<(i32, RefItem)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, RefItem)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_  = & position ; temporary!(__tmp_6 = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) } { 'for_body: { { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_7 = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__  = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__new_75_struct_std_pair_const_int__struct_RefItem_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, RefItem) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__RefItem__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__RefItem__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_32 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_36 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__RefItem_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); { return { temporary!(__tmp_8: (std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_8, std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_8 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__RefItem__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__new_75_const_struct_std_pair_const_int__struct_RefItem__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__RefItem__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__RefItem__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i32 >, args_3: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); let args_3 = (args_3.as_ptr() as *mut i32 ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_RefItem__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, RefItem) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let args = (args.as_ptr() as *const (i32, RefItem) ); return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_RefItem_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, RefItem) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let args = (args.as_ptr() as *mut (i32, RefItem) ); return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, RefItem)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, RefItem)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_30 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, RefItem)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, RefItem)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, RefItem)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, RefItem)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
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
            temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_9, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_9 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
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
        __return .write ( { temporary!(__tmp_10: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_10 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_10 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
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
        __return .write ( { temporary!(__tmp_11: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_11 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_11 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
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
        __return .write ( { temporary!(__tmp_12: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_12 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_12 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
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
    pub unsafe fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_struct_Item_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Item>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Item);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_struct_Item_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_8_struct_Item(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Item>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Item);
        std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::__try_emplace_12_const_int_ref_struct_Item ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_13: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( { temporary!(__tmp_13 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_13 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_struct_Item_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<Item>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Item);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_14: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( { temporary!(__tmp_14 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_14 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_struct_Item(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<Item>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___);
        let key = (key.as_ptr() as *const i32);
        let args = (args.as_ptr() as *mut Item);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_15: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__Item__  = ( { temporary!(__tmp_15 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_struct_Item ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_15 ) , LvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__Item___std___cpp2rust_key_of_map_int__Item___std_less_int___std_allocator_std_pair_const_int__Item____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__RefItem__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__RefItem__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_> for std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ { unsafe fn upcast(__p: *mut std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ) } }
impl Downcast<std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___> for std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_ ) -> *mut std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___  { (derived_ptr!(__p, std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___, __base) as *mut std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ ) } }
impl std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ );
        std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ );
        std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ );
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::__try_emplace_12_const_int_ref_int_ref_int ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref_int_ref_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
        args_1: LvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___ );
        let key = (key.as_ptr() as *const i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_16: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__RefItem__  = ( { temporary!(__tmp_16 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_int_ref_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_16 ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__RefItem___std___cpp2rust_key_of_map_int__RefItem___std_less_int___std_allocator_std_pair_const_int__RefItem____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
pub static mut calls_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut made_42: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_43: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_44: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<Item>>) {
        let other = (other.as_ptr() as *const Item);
        (&raw mut (*this).value).write((*other).value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<Item>) {
        let other = (other.as_ptr() as *mut Item);
        (&raw mut (*this).value).write((*other).value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)).prefix_inc();
        (*other).value = -1_i32;
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn argument_45(item: LvalueRef<Item>) -> LvalueRef<Item> {
    let item = (item.as_ptr() as *mut Item);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)).prefix_inc();
    return LvalueRef::bind(item);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct RefItem {
    pub value: i32,
}
impl RefItem {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)).prefix_inc();
    }
}
impl Default for RefItem {
    fn default() -> Self {
        unsafe { RefItem { value: 0 } }
    }
}
pub unsafe fn reference_46(counter: LvalueRef<i32>) -> LvalueRef<i32> {
    let counter = (counter.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)).prefix_inc();
    return LvalueRef::bind(counter);
}
pub static mut global_map_47: std::cell::LazyCell<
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_map_47),
            ))
        });
        __static
    }
});
pub static mut global_key_48: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_counter_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut seed_50: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_map_47)) ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_48)) ) , ) ).as_ptr() as *mut i32 ) ) = 10 ;
        0
    }
});
pub static mut global_hit_51: std::cell::LazyCell<(
    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ) = ZeroInitialization::zero_init();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_map_47)) ) , &raw mut __v , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_48)) ) , LvalueRef ::bind ( & mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_49)) .prefix_inc() ) ) , ) ;
        __v
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_49)) == (1))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_51)).1))
        && (((*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_51)).0,
            ),
        ))
        .1) == (10));
    let mut rows: i32 = 0;
    {
        let mut subset: i32 = 0;
        'loop_: while ((subset) < (8)) {
            'for_body: {
                {
                    let mut key: i32 = 0;
                    'loop_: while ((key) < (3)) {
                        'for_body: {
                            {
                                let mut initial: i32 = 0;
                                'loop_: while ((initial) < (3)) {
                                    'for_body: {
                                        {
                                            let mut post: i32 = 0;
                                            'loop_: while ((post) < (2)) {
                                                'for_body: {
                                                    object!(m, std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1());
                                                    let mut size: i32 = 0;
                                                    {
                                                        let mut k: i32 = 0;
                                                        'loop_: while ((k) < (3)) {
                                                            'for_body: {
                                                                if (((subset) & ((1) << (k))) != 0)
                                                                {
                                                                    ( * ((std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & k ) , ) ).as_ptr() as *mut i32 ) ) = ( ( 10 ) + ( k ) ) ;
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            k.prefix_inc();
                                                        }
                                                    }
                                                    let mut counter: i32 = initial;
                                                    object!(result, ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) ), |result| { temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());if ( post != 0 ) { ( { temporary!(__tmp_17 = counter .postfix_inc() ); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(&raw mut m ) , result , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_17 ) , ) } ) ;
} else { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int_ref ( LvalueRef::bind(&raw mut m ) , result , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut ( * counter .prefix_inc() ) ) , ) ;
}  });
                                                    let mut hit: bool =
                                                        (((subset) & ((1) << (key))) != (0));
                                                    ok = ((ok as i32)
                                                        & (((counter) == ((initial) + (1)))
                                                            as i32))
                                                        != 0;
                                                    ok = ((ok as i32)
                                                        & (((((result).1) as i32)
                                                            == (!(hit) as i32))
                                                            as i32))
                                                        != 0;
                                                    let mut found: bool = {
                                                        temporary!(__tmp_18: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
                                                        ({
                                                            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & (result ).0 ;
                                                            temporary!(__tmp_18 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & key ) , ) );
                                                            operator_eq_37(
                                                                LvalueRef::bind(_a),
                                                                LvalueRef::bind(&mut __tmp_18),
                                                            )
                                                        })
                                                    };
                                                    ok = ((ok as i32) & (found as i32)) != 0;
                                                    ok = ( ( ok as i32 ) & ( ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (result ).0 ) , ) ) ).0 ) == ( key ) ) ) as i32 ) ) != 0 ;
                                                    ok = ( ( ok as i32 ) & ( ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(&raw const (result ).0 ) , ) ) ).1 ) == ( ( if hit { ( ( 10 ) + ( key ) ) } else { ( ( initial ) + ( ( ! ( ( post != 0 ) ) as i32 ) ) ) } ) ) ) ) as i32 ) ) != 0 ;
                                                    ok = ( ( ok as i32 ) & ( ( ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( ( ( ( ( size ) + ( ( ! ( hit ) as i32 ) ) ) ) as usize ) ) ) ) as i32 ) ) != 0 ;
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
                        key.prefix_inc();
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
    let mut key: i32 = 0;
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_19 = 10);
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_int ( LvalueRef::bind(&raw mut items ) , &raw mut __v , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_19 ) , )
            });
        }
    };
    object!(source, Item::constructor_2(20));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43))
    };
    object!(
        hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |hit| {
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item_ref ( LvalueRef::bind(&raw mut items ) , hit , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( ((argument_45 ( LvalueRef ::bind ( & mut source ) , ) ).as_ptr() as *mut Item ) ) , )
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & (((!((hit).1))
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                LvalueRef::bind(&raw const (hit).0),
            ))
            .1
            .value) == (10))) as i32))
        != 0;
    object!(
        move_hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |move_hit| {
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(&raw mut items ) , move_hit , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( ((argument_45 ( LvalueRef ::bind ( & mut source ) , ) ).as_ptr() as *mut Item ) ) , )
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32) & (((!((move_hit).1)) && ((source.value) == (20))) as i32)) != 0;
    key.prefix_inc();
    object!(
        copied,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |copied| {
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item_ref ( LvalueRef::bind(&raw mut items ) , copied , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( ((argument_45 ( LvalueRef ::bind ( & mut source ) , ) ).as_ptr() as *mut Item ) ) , )
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & ((((copied).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                LvalueRef::bind(&raw const (copied).0),
            ))
            .1
            .value) == (20))) as i32))
        != 0;
    key.prefix_inc();
    object!(
        moved,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |moved| {
            std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(&raw mut items ) , moved , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( ((argument_45 ( LvalueRef ::bind ( & mut source ) , ) ).as_ptr() as *mut Item ) ) , )
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) == (1)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & ((((moved).1)
            && (((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
                LvalueRef::bind(&raw const (moved).0),
            ))
            .1
            .value) == (20))
            && ((source.value) == (-1_i32))) as i32))
        != 0;
    object!(refs, std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::constructor_1());
    key = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_20 = 5);
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut refs ) , &raw mut __v , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( & mut counter ) , RvalueRef ::bind ( & mut __tmp_20 ) , )
            });
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) = 0;
    object!(
        ref_hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
            bool
        )),
        |ref_hit| {
            temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_21 = 2);
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut refs ) , ref_hit , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( ((reference_46 ( LvalueRef ::bind ( & mut counter ) , ) ).as_ptr() as *mut i32 ) ) , RvalueRef ::bind ( & mut __tmp_21 ) , )
            })
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)) == (5))
            && ((counter) == (5))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (0))
            && (!((ref_hit).1))) as i32))
        != 0;
    key.prefix_inc();
    object!(
        ref_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_,
            bool
        )),
        |ref_new| {
            temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_22 = 2);
                std_map_int__RefItem__std_less_int___std_allocator_std_pair_const_int__RefItem___::try_emplace_8_int_ref_int ( LvalueRef::bind(&raw mut refs ) , ref_new , LvalueRef ::bind ( & key ) , LvalueRef ::bind ( ((reference_46 ( LvalueRef ::bind ( & mut counter ) , ) ).as_ptr() as *mut i32 ) ) , RvalueRef ::bind ( & mut __tmp_22 ) , )
            })
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)) == (6))
            && ((counter) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (1))
            && ((ref_new).1)) as i32))
        != 0;
    ok = ( ( ok as i32 ) & ( ( ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ :: operator_arrow ( LvalueRef::bind(&raw const (ref_hit ).0 ) , ) ) ).1 . value ) == ( 5 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ :: operator_arrow ( LvalueRef::bind(&raw const (ref_new ).0 ) , ) ) ).1 . value ) == ( 7 ) ) ) ) as i32 ) ) != 0 ;
    key = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43))
    };
    object!(
        temporary_hit,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |temporary_hit| {
            temporary!(__tmp_23: Item = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_23, Item::constructor_2(&raw mut __tmp_23, 30));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(&raw mut items ) , temporary_hit , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_23 ) , )
            })
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) == (0))
            && (!((temporary_hit).1))) as i32))
        != 0;
    key.prefix_inc();
    key.prefix_inc();
    key.prefix_inc();
    object!(
        temporary_new,
        ((
            std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_,
            bool
        )),
        |temporary_new| {
            temporary!(__tmp_24: Item = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_24, Item::constructor_2(&raw mut __tmp_24, 40));
                std_map_int__Item__std_less_int___std_allocator_std_pair_const_int__Item___::try_emplace_8_struct_Item ( LvalueRef::bind(&raw mut items ) , temporary_new , LvalueRef ::bind ( & key ) , RvalueRef ::bind ( & mut __tmp_24 ) , )
            })
        }
    );
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)) == (0))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)) == (1))
            && ((temporary_new).1)) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*std___cpp2rust_tree_iterator_std_pair_const_int__Item___false_::operator_arrow(
            LvalueRef::bind(&raw const (temporary_new).0),
        ))
        .1
        .value)
            == (40)) as i32))
        != 0;
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (rows),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_41)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_42)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_43)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_44)),
    );
    return if ok { 0 } else { 1 };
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
{
    type IndirectionResult = LvalueRef<(i32, RefItem)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, RefItem)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, RefItem))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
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
        Item::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Item::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for RefItem {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for RefItem {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__RefItem___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_41);
    std::cell::LazyCell::force(&*&raw const made_42);
    std::cell::LazyCell::force(&*&raw const copies_43);
    std::cell::LazyCell::force(&*&raw const moves_44);
    std::cell::LazyCell::force(&*&raw const global_map_47);
    std::cell::LazyCell::force(&*&raw const global_key_48);
    std::cell::LazyCell::force(&*&raw const global_counter_49);
    std::cell::LazyCell::force(&*&raw const seed_50);
    std::cell::LazyCell::force(&*&raw const global_hit_51);
}
