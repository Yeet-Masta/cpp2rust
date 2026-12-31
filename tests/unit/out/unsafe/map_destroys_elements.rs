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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, T);
    type Pointer = *mut (i32, T);
    type Reference = LvalueRef<(i32, T)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__T___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, T);
    type Pointer = *const (i32, T);
    type Reference = LvalueRef<Const<(i32, T)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___false__
{
    type DifferenceType = isize;
    type ValueType = (T, i32);
    type Pointer = *mut (T, i32);
    type Reference = LvalueRef<(T, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_T__int___true__
{
    type DifferenceType = isize;
    type ValueType = (T, i32);
    type Pointer = *const (T, i32);
    type Reference = LvalueRef<Const<(T, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false__ { type DifferenceType = isize ; type ValueType = (i32, std_shared_ptr_T_) ; type Pointer = *mut (i32, std_shared_ptr_T_) ; type Reference = LvalueRef<(i32, std_shared_ptr_T_) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true__ { type DifferenceType = isize ; type ValueType = (i32, std_shared_ptr_T_) ; type Pointer = *const (i32, std_shared_ptr_T_) ; type Reference = LvalueRef<Const<(i32, std_shared_ptr_T_) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_less_T_ {
    __empty: u8,
}
impl std_less_T_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<T>>,
        b: LvalueRef<Const<T>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_T_);
        let a = (a.as_ptr() as *const T);
        let b = (b.as_ptr() as *const T);
        return ({
            let _a: *const T = a;
            operator_lt_0(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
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
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, T)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__T__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__T__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_2_1(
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, T)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__T__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__T__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_2_2(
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
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    args: LvalueRef<Const<(i32, T)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, T)>);
    let args = (args.as_ptr() as *const (i32, T));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__T__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__T__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<T>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(T, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut T);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_T__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_T__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<T>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(T, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const T);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_T__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_T__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_2_2(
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    args: RvalueRef<(i32, T)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, T)>);
    let args = (args.as_ptr() as *mut (i32, T));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__T__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__T__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__T__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    args: LvalueRef<Const<(T, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(T, i32)>);
    let args = (args.as_ptr() as *const (T, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_T__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_T__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_1_3(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    args: RvalueRef<(T, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(T, i32)>);
    let args = (args.as_ptr() as *mut (T, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_T__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_T__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_T__int__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
    args: LvalueRef<Const<(i32, std_shared_ptr_T_)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    let args = (args.as_ptr() as *const (i32, std_shared_ptr_T_));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
    args: RvalueRef<(i32, std_shared_ptr_T_)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    let args = (args.as_ptr() as *mut (i32, std_shared_ptr_T_));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>::zero_init(),
                ));
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__T__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, T)>);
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
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_T__int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(T, i32)>);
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
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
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
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(i32, T)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, T)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_16(
    __return: *mut CxxAllocator<(T, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(T, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_17(
    __return: *mut CxxAllocator<(i32, std_shared_ptr_T_)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, T)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, T)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_19(
    a: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(T, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(T, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, T)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, T)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_22(
    a: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(T, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(T, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_23(
    a: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(i32, T)>>,
    other: LvalueRef<CxxAllocator<(i32, T)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, T)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, T)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(T, i32)>>,
    other: LvalueRef<CxxAllocator<(T, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(T, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(T, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<(i32, std_shared_ptr_T_)>>,
    other: LvalueRef<CxxAllocator<(i32, std_shared_ptr_T_)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, std_shared_ptr_T_)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, std_shared_ptr_T_)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(i32, T)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, T)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, T)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, T)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(T, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(T, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(T, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(T, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(i32, std_shared_ptr_T_)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, std_shared_ptr_T_)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, std_shared_ptr_T_)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, std_shared_ptr_T_)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__T_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__T_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, T)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, T));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_T__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_T__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(T, i32)>>) -> LvalueRef<Const<T>> {
        let value = (value.as_ptr() as *const (T, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_shared_ptr_T__ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_shared_ptr_T__ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, std_shared_ptr_T_)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, std_shared_ptr_T_));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__T__,
    pub __allocator_: *mut CxxAllocator<(i32, T)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__T__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, T)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, T)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__T__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_T__int__,
    pub __allocator_: *mut CxxAllocator<(T, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_T__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(T, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(T, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_T__int__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
    pub __allocator_: *mut CxxAllocator<(i32, std_shared_ptr_T_)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, std_shared_ptr_T_)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, std_shared_ptr_T_)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__T___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__T____std_pair_const_int__T___std_allocator_std_pair_const_int__T___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_T__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_T__int____std_pair_const_T__int___std_allocator_std_pair_const_T__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T_____std_pair_const_int__std_shared_ptr_T____std_allocator_std_pair_const_int__std_shared_ptr_T____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(i32, T)>>) {
        let args = (args.as_ptr() as *const (i32, T));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, T)>) {
        let args = (args.as_ptr() as *mut (i32, T));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            T::constructor_1(&raw mut (*&raw mut (*this).value).1, 0);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub unsafe fn constructor_2_2(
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
            T::constructor_1(&raw mut (*&raw mut (*this).value).1, (*args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, T),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__T__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__T__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__T__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__T__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__T__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__T__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__T__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_int__T__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__T__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__T__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(T, i32)>>) {
        let args = (args.as_ptr() as *const (T, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(T, i32)>) {
        let args = (args.as_ptr() as *mut (T, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<T>,
    ) {
        let key = (key.as_ptr() as *mut T);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            T::constructor_3(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<T>>,
    ) {
        let key = (key.as_ptr() as *const T);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            T::constructor_2(&raw mut (*&raw mut (*this).value).0, LvalueRef::bind(key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (T, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_T__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_T__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_T__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_T__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_T__int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_T__int__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_T__int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_T__int__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_T__int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_T__int__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(i32, std_shared_ptr_T_)>>,
    ) {
        let args = (args.as_ptr() as *const (i32, std_shared_ptr_T_));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, std_shared_ptr_T_)>) {
        let args = (args.as_ptr() as *mut (i32, std_shared_ptr_T_));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(<std_shared_ptr_T_>::default());
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, std_shared_ptr_T_),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_30(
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
pub unsafe fn __cpp2rust_tree_previous_31(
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
pub unsafe fn __cpp2rust_tree_replace_32(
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
pub unsafe fn __cpp2rust_tree_rotate_left_33(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_32(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_34(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_32(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_35(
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
                __cpp2rust_tree_rotate_left_33(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_34(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_34(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_33(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_36(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_37(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_30(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_31(link);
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
        __cpp2rust_tree_replace_32(header, link, child);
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
            __cpp2rust_tree_replace_32(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_32(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_36((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_33(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_36(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_36(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_36(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_34(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_33(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_34(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_36(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_36(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_36(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_33(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_34(header, parent);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, T)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__T__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__T__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, T) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__T__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__T__))
            .value as *mut (i32, T));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, T);
    type Pointer = *mut (i32, T);
    type Reference = LvalueRef<(i32, T)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
    ) {
        let other =
            (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, T)>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__T__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__T__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__T___true_);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__T___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, T);
    type Pointer = *const (i32, T);
    type Reference = LvalueRef<Const<(i32, T)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(T, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_T__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_T__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (T, i32) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_T__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_T__int__))
            .value as *mut (T, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    type DifferenceType = isize;
    type ValueType = (T, i32);
    type Pointer = *mut (T, i32);
    type Reference = LvalueRef<(T, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
    ) {
        let other =
            (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(T, i32)>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_T__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_T__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_T__int___true_);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_T__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    type DifferenceType = isize;
    type ValueType = (T, i32);
    type Pointer = *const (T, i32);
    type Reference = LvalueRef<Const<(T, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(i32, std_shared_ptr_T_)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, std_shared_ptr_T_) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___))
            .value as *mut (i32, std_shared_ptr_T_));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>
    {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type DifferenceType = isize;
    type ValueType = (i32, std_shared_ptr_T_);
    type Pointer = *mut (i32, std_shared_ptr_T_);
    type Reference = LvalueRef<(i32, std_shared_ptr_T_)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(i32, std_shared_ptr_T_)>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    type DifferenceType = isize;
    type ValueType = (i32, std_shared_ptr_T_);
    type Pointer = *const (i32, std_shared_ptr_T_);
    type Reference = LvalueRef<Const<(i32, std_shared_ptr_T_)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_>>,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_41(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_42(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_43(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_>>,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_44(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__T___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_45(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_T__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_46(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, T)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_30 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__T__  = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); if { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ZeroInitialization::zero_init());temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = & first ; temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = & last ; temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = & first ; operator_ne_41 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(&raw mut __tmp_2, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_int__T___false_, std___cpp2rust_tree_iterator_std_pair_const_int__T___false_) ), |range| std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::equal_range_62 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_47 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__upper_bound_80_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__T___false_, std___cpp2rust_tree_iterator_std_pair_const_int__T___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); __cpp2rust_tree_erase_37 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__T__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__T__ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__T__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); if ( { let _a: *const CxxAllocator<(i32, T)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, T)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_44 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__T__  = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_struct_std_pair_const_int__struct_T_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, T) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__T__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__T__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_31 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__T__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_35 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__T___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__T___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__T__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__T_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__T__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_int__T___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_6, std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__T__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__T__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_const_struct_std_pair_const_int__struct_T__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__T__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__T__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) } ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__struct_T__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, T) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let args = (args.as_ptr() as *const (i32, T) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__struct_T_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, T) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__T__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let args = (args.as_ptr() as *mut (i32, T) ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, T)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, T)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, T)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, T)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, T)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, T)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_T_,
    allocator_: CxxAllocator<(T, i32)>,
}
impl std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_T_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_30 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_T__int__  = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); if { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = & first ; temporary!(__tmp_7 = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = & last ; temporary!(__tmp_8 = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ) } { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = & first ; operator_ne_42 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_9, std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(&raw mut __tmp_9, LvalueRef::bind(temporary!(__tmp_10 = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<T >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_T__int___false_, std___cpp2rust_tree_iterator_std_pair_const_T__int___false_) ), |range| std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::equal_range_62 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::erase_47 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<T >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__lower_bound_79_struct_T ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<T >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__upper_bound_80_struct_T ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_T__int___false_, std___cpp2rust_tree_iterator_std_pair_const_T__int___false_) , key: LvalueRef<Const<T >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); __return .write ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); __cpp2rust_tree_erase_37 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_T__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_T__int__ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_T__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); if ( { let _a: *const CxxAllocator<(T, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(T, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = & position ; temporary!(__tmp_11 = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) } ) } { 'for_body: { { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_T__int__  = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_struct_std_pair_const_struct_T__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (T, i32) ) ) ) , ) ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<T >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_T__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_T__int__ ) ) . value ) , ) ).as_ptr() as *const T ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<T >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_T_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const T ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_31 ( parent , ) ;
} return if std_less_T_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const T ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_T__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_T_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const T ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const T ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_35 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_T__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_T__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_T__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_T__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const T ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_T__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const T ) ) , ) ;
;
;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_T__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); { return { temporary!(__tmp_13: (std___cpp2rust_tree_iterator_std_pair_const_T__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_13, std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_13 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_T__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_T__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_const_struct_std_pair_const_struct_T__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_T__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_T__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_struct_T ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<T >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut T ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_struct_T_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<T >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const T ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_struct_T__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(T, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let args = (args.as_ptr() as *const (T, i32) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_struct_T__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(T, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_T__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let args = (args.as_ptr() as *mut (T, i32) ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_struct_T ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<T >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_T_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const T ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_struct_T ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<T >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let key = (key.as_ptr() as *const T ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_T_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const T ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(T, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(T, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(T, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(T, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(T, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(T, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, std_shared_ptr_T_)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_17 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_30 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); if { temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = ZeroInitialization::zero_init());temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = & first ; temporary!(__tmp_14 = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = & last ; temporary!(__tmp_15 = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_15 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = & first ; operator_ne_43 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = ZeroInitialization::zero_init());temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_16, std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(&raw mut __tmp_16, LvalueRef::bind(temporary!(__tmp_17 = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_) ), |range| std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::equal_range_62 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::erase_47 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__upper_bound_80_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); __cpp2rust_tree_erase_37 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); if ( { let _a: *const CxxAllocator<(i32, std_shared_ptr_T_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, std_shared_ptr_T_)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_18: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = & position ; temporary!(__tmp_18 = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_18 ) , ) } ) } { 'for_body: { { temporary!(__tmp_19: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_19 = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__new_75_struct_std_pair_const_int__class_std_shared_ptr_struct_T___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, std_shared_ptr_T_) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_31 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_35 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_shared_ptr_T__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); { return { temporary!(__tmp_20: (std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_20, std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_20 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__new_75_const_struct_std_pair_const_int__class_std_shared_ptr_struct_T____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__class_std_shared_ptr_struct_T____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, std_shared_ptr_T_) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let args = (args.as_ptr() as *const (i32, std_shared_ptr_T_) ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__class_std_shared_ptr_struct_T___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, std_shared_ptr_T_) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let args = (args.as_ptr() as *mut (i32, std_shared_ptr_T_) ); return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, std_shared_ptr_T_)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, std_shared_ptr_T_)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, std_shared_ptr_T_)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, std_shared_ptr_T_)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, std_shared_ptr_T_)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, std_shared_ptr_T_)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__T__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__T__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_> for std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ { unsafe fn upcast(__p: *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ) } }
impl Downcast<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___> for std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_ ) -> *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___  { (derived_ptr!(__p, std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___, __base) as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ ) } }
impl std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<T> {
        let this = (this.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_21: (std___cpp2rust_tree_iterator_std_pair_const_int__T___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_21, std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_21 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _key: *mut i32 = key;
            let _args: *mut i32 = value;
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::__try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , )
        });
        return;
    }
    pub unsafe fn try_emplace_9_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::__try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::__try_emplace_12_int(
            LvalueRef::bind(this),
            __return,
            RvalueRef::bind(key),
        );
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_22: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__T__  = ( { temporary!(__tmp_22 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_22 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_23: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__T__  = ( { temporary!(__tmp_23 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut i32  = key ; let _args_2: *mut i32  = args ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_23 ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_T__int__value_compare {
    compare_: std_less_T_,
}
impl std_map_T__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ { pub __base : std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ , }
impl Upcast<std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_> for std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ { unsafe fn upcast(__p: *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ ) -> *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ) } }
impl Downcast<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___> for std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_ ) -> *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___  { (derived_ptr!(__p, std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___, __base) as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ ) } }
impl std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<T>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        let key = (key.as_ptr() as *const T);
        return LvalueRef::bind({
            temporary!(__tmp_24: (std___cpp2rust_tree_iterator_std_pair_const_T__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_24, std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_24 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<T>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        let key = (key.as_ptr() as *mut T);
        return LvalueRef::bind({
            temporary!(__tmp_25: (std___cpp2rust_tree_iterator_std_pair_const_T__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_25, std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_25 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_T__int___false_,
            bool,
        ),
        key: LvalueRef<Const<T>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        let key = (key.as_ptr() as *const T);
        std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::__try_emplace_12_const_struct_T_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_T__int___false_,
            bool,
        ),
        key: RvalueRef<T>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        let key = (key.as_ptr() as *mut T);
        std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::__try_emplace_12_struct_T ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_struct_T(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_T__int___false_,
            bool,
        ),
        key: RvalueRef<T>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        let key = (key.as_ptr() as *mut T);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_26: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_T__int__  = ( { temporary!(__tmp_26 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_struct_std___cpp2rust_mapped_struct_T ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_26 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_struct_T_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_T__int___false_,
            bool,
        ),
        key: LvalueRef<Const<T>>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___);
        let key = (key.as_ptr() as *const T);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_27: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_T__int__  = ( { temporary!(__tmp_27 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__new_75_struct_std___cpp2rust_mapped_const_struct_T_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_27 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_shared_ptr_T___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_shared_ptr_T___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_> for std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ { unsafe fn upcast(__p: *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ) } }
impl Downcast<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____> for std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_ ) -> *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____  { (derived_ptr!(__p, std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____, __base) as *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ) } }
impl std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<std_shared_ptr_T_ > { let this = (this.as_ptr() as *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ); let key = (key.as_ptr() as *mut i32 ); return LvalueRef ::bind ( { temporary!(__tmp_28: (std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_28, std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_28 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_29: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_shared_ptr_T___  = ( { temporary!(__tmp_29 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_29 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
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
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
impl std_shared_ptr_T_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut T) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_T_::__new_block_39_struct_T(p, FalseType));
        std_shared_ptr_T_::__share_this_43_struct_T(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_T_ {
    pointer_: *mut T,
    block_: *mut std___control_block,
}
impl std_shared_ptr_T_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_T_>>) {
        let other = (other.as_ptr() as *const std_shared_ptr_T_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_T_>) {
        let other = (other.as_ptr() as *mut std_shared_ptr_T_);
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_T_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_T_);
        let other = (other.as_ptr() as *mut std_shared_ptr_T_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    unsafe fn __new_block_39_struct_T(
        mut p: *mut T,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<T>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_T_ =
                            Box::leak(Box::new(<std___pointer_block_T_>::zero_init()));
                        std___pointer_block_T_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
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
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_T_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut T,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_T_);
    }
    unsafe fn __share_this_43_struct_T(this: LvalueRef<Self>, mut p: *mut T) {
        let this = (this.as_ptr() as *mut std_shared_ptr_T_);
        std_shared_ptr_T_::__share_42_struct_T_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_T_);
        std___control_block::release((*this).block_);
    }
}
impl MoveAssignable for std_shared_ptr_T_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_T_>,
    ) -> LvalueRef<std_shared_ptr_T_> {
        let this = (this.as_ptr() as *mut std_shared_ptr_T_);
        let other = (other.as_ptr() as *mut std_shared_ptr_T_);
        {
            temporary!(__tmp_30: std_shared_ptr_T_ = ZeroInitialization::zero_init());
            std_shared_ptr_T_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_30,
                        std_shared_ptr_T_::constructor_11(
                            &raw mut __tmp_30,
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
impl Default for std_shared_ptr_T_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_T_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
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
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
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
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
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
pub struct std___pointer_block_T_ {
    pub __base: std___control_block,
    pointer_: *mut T,
}
impl std___pointer_block_T_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_T_>(c"St15__pointer_blockI1TE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_T_, __base)
                as *mut std___pointer_block_T_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_T_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_T_, __base)
                as *mut std___pointer_block_T_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_T_, __base)
                as *mut std___pointer_block_T_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_T_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_T_,
                    __base
                ) as *mut std___pointer_block_T_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_T_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_T_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_T_ {
    unsafe fn upcast(__p: *mut std___pointer_block_T_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_T_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_T_ {
        (derived_ptr!(__p, std___pointer_block_T_, __base) as *mut std___pointer_block_T_)
    }
}
impl Polymorphic for std___pointer_block_T_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_T_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_T_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_T_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_T_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_T_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut T) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_T_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_T_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_T_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_T_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_T_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_T_ {}
pub unsafe fn make_shared_47(__return: *mut std_shared_ptr_T_, args: RvalueRef<i32>) {
    let args = (args.as_ptr() as *mut i32);
    let mut p: *mut T = {
        let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
        T::constructor_1(__p, (*args));
        __p
    };
    std_shared_ptr_T_::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        libc::printf(c"T%d ".as_ptr() as *const libc::c_char, (v));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = (o.as_ptr() as *const T);
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = (o.as_ptr() as *mut T);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        libc::printf(c"m%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
impl CopyAssignable for T {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = (this.as_ptr() as *mut T);
        let o = (o.as_ptr() as *const T);
        (*this).v = (*o).v;
        libc::printf(c"=%d ".as_ptr() as *const libc::c_char, ((*this).v));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut T);
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
pub unsafe fn operator_lt_0(a: LvalueRef<Const<T>>, b: LvalueRef<Const<T>>) -> bool {
    let a = (a.as_ptr() as *const T);
    let b = (b.as_ptr() as *const T);
    return (((*a).v) < ((*b).v));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(
            m,
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::constructor_1()
        );
        {
            temporary!(__tmp_31: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_31 = 1);
                std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_31 ) , )
            })
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (
                    std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
                    bool,
                ) = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_32 = 2);
                    temporary!(__tmp_33 = 20);
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_32 ) , RvalueRef ::bind ( & mut __tmp_33 ) , )
                });
            }
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (
                    std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
                    bool,
                ) = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_34 = 2);
                    temporary!(__tmp_35 = 21);
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::emplace_7_int_int_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_34 ) , RvalueRef ::bind ( & mut __tmp_35 ) , )
                });
            }
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_36 = 1);
                std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_48 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_36 ) , )
            })
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (
                    std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
                    bool,
                ) = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_37 = 3);
                    temporary!(__tmp_38 = 30);
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::try_emplace_9_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_37 ) , RvalueRef ::bind ( & mut __tmp_38 ) , )
                });
            }
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_40: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (
                    std___cpp2rust_tree_iterator_std_pair_const_int__T___false_,
                    bool,
                ) = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_39 = 3);
                    temporary!(__tmp_40 = 31);
                    std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::try_emplace_9_int ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_39 ) , RvalueRef ::bind ( & mut __tmp_40 ) , )
                });
            }
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_41: std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ = {
                    let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_tree_iterator_std_pair_const_int__T___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_41 = std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
                    __v
                };
                std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::erase_46 ( LvalueRef::bind(&raw mut m . __base ) , _position , )
            })
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        std___cpp2rust_tree_int__std_pair_const_int__T___std___cpp2rust_key_of_map_int__T___std_less_int___std_allocator_std_pair_const_int__T____true_::clear ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        {
            temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_42 = 7 ); std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_42 ) , ) } ) ).as_ptr() as *mut T ) ) . v = 7
        };
        {
            temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_43 = 8 ); std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_43 ) , ) } ) ).as_ptr() as *mut T ) ) . v = 8
        };
        object!(
            n,
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::constructor_3(
                LvalueRef::bind(&m)
            )
        );
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        object!(
            o,
            std_map_int__T__std_less_int___std_allocator_std_pair_const_int__T___::constructor_4(
                RvalueRef::bind(&mut n)
            )
        );
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(
            m,
            std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::constructor_1()
        );
        {
            temporary!(__tmp_44: T = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_44, T::constructor_1(&raw mut __tmp_44, 1 ) ); std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_44 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 2
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        object!(k, T::constructor_1(5));
        (*((std_map_T__int__std_less_T___std_allocator_std_pair_const_T__int___::operator_index_3(
            LvalueRef::bind(&raw mut m),
            LvalueRef::bind(&k),
        ))
        .as_ptr() as *mut i32)) = 1;
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        std___cpp2rust_tree_T__std_pair_const_T__int___std___cpp2rust_key_of_map_T__int___std_less_T___std_allocator_std_pair_const_T__int____true_::erase_48 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & k ) , ) ;
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(m, std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____::constructor_1());
        {
            temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_45: std_shared_ptr_T_ = ZeroInitialization::zero_init());
            temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_45,
                    ({
                        temporary!(__tmp_46 = 4);
                        make_shared_47(&raw mut __tmp_45, RvalueRef::bind(&mut __tmp_46))
                    })
                );
                assign!(( * ((( { temporary!(__tmp_47 = 1 ); std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_47 ) , ) } ) ).as_ptr() as *mut std_shared_ptr_T_ ) )  = RvalueRef(__tmp_45))
            })
        };
        {
            temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_48: std_shared_ptr_T_ = ZeroInitialization::zero_init());
            temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_48,
                    ({
                        temporary!(__tmp_49 = 5);
                        make_shared_47(&raw mut __tmp_48, RvalueRef::bind(&mut __tmp_49))
                    })
                );
                assign!(( * ((( { temporary!(__tmp_50 = 2 ); std_map_int__std_shared_ptr_T___std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_50 ) , ) } ) ).as_ptr() as *mut std_shared_ptr_T_ ) )  = RvalueRef(__tmp_48))
            })
        };
        {
            temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_51 = 1);
                std___cpp2rust_tree_int__std_pair_const_int__std_shared_ptr_T____std___cpp2rust_key_of_map_int__std_shared_ptr_T____std_less_int___std_allocator_std_pair_const_int__std_shared_ptr_T_____true_::erase_48 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_51 ) , )
            })
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    type IndirectionResult = LvalueRef<(i32, T)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, T)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, T))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    type IndirectionResult = LvalueRef<(T, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(T, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (T, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type IndirectionResult = LvalueRef<(i32, std_shared_ptr_T_)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, std_shared_ptr_T_)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, std_shared_ptr_T_))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for T {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        T::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for T {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        T::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for T {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        T::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_T_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_shared_ptr_T_::constructor_9(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_T_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_shared_ptr_T_::constructor_11(__return, RvalueRef::bind(args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, T)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, T)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, T))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    type IndirectionResult = LvalueRef<Const<(T, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(T, i32)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (T, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    type IndirectionResult = LvalueRef<Const<(i32, std_shared_ptr_T_)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, std_shared_ptr_T_)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, std_shared_ptr_T_))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__T___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_T__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_shared_ptr_T____true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_shared_ptr_T_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_T_::copy_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
