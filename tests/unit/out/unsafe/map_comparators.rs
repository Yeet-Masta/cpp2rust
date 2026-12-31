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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_int_ {
    __empty: u8,
}
impl std_greater_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) > (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: u8,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (*a).compare_chars((*b).chars()).is_lt();
    }
    pub unsafe fn operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: *const [libc::c_char; 2],
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return basic_string_operator_Less_0((*a).as_ptr(), LvalueRef::bind(b));
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_char__ref_arr2arr(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: *const [libc::c_char; 2],
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        return basic_string_operator_Less_1(LvalueRef::bind(a), (*b).as_ptr());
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, libc::c_char) {
        let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ );
        let mut position: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ =
            (*this).base_;
        std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_dec_8(
            LvalueRef::bind(&raw mut position),
        );
        return ((std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_deref(
            LvalueRef::bind(&raw const position),
        ))
        .as_ptr() as *mut (i32, libc::c_char));
    }
}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *mut (i32, libc::c_char);
    type Reference = LvalueRef<(i32, libc::c_char)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *const (i32, libc::c_char);
    type Reference = LvalueRef<Const<(i32, libc::c_char)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_2(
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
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
pub unsafe fn __cpp2rust_new_node_4(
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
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
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_4(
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_1(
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
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: LvalueRef<Const<(i32, libc::c_char)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    let args = (args.as_ptr() as *const (i32, libc::c_char));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: RvalueRef<(i32, libc::c_char)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    let args = (args.as_ptr() as *mut (i32, libc::c_char));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_11(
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
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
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
pub unsafe fn __cpp2rust_copied_14(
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
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(i32, libc::c_char)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_16(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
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
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_19(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_20(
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
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_22(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    other: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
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
pub struct std___cpp2rust_key_of_map_int__char_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__char_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, libc::c_char)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, libc::c_char));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_11 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
    pub __allocator_: *mut CxxAllocator<(i32, libc::c_char)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, libc::c_char)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, libc::c_char)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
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
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
pub unsafe fn __cpp2rust_equal_29(
    a: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
    b: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let b = (b.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let mut i : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_19 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_19 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &i;
            temporary!(__tmp_0 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_0))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &j;
            temporary!(__tmp_1 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_1))
        })
    } {
        if !(Cpp17EqualityComparable::is_equal(
            ((std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const (i32, i32))
                .bind_lvalue_const(),
            ((std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const (i32, i32))
                .bind_lvalue_const(),
        )) {
            return false;
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_inc_6(
            LvalueRef::bind(&raw mut i),
        );
        std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_inc_6(
            LvalueRef::bind(&raw mut j),
        );
    }
    return {
        temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &i;
            temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_31(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &j;
            temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_eq_31(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })
    };
}
pub unsafe fn __cpp2rust_less_32(
    a: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
    b: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let b = (b.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let mut i : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_19 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_19 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &i;
            temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &j;
            temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })
    } {
        if LessThanComparable::is_less(
            ((std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const (i32, i32))
                .bind_lvalue_const(),
            ((std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const (i32, i32))
                .bind_lvalue_const(),
        ) {
            return true;
        }
        if LessThanComparable::is_less(
            ((std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_deref(
                LvalueRef::bind(&raw const j),
            ))
            .as_ptr() as *const (i32, i32))
                .bind_lvalue_const(),
            ((std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_deref(
                LvalueRef::bind(&raw const i),
            ))
            .as_ptr() as *const (i32, i32))
                .bind_lvalue_const(),
        ) {
            return false;
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_inc_6(
            LvalueRef::bind(&raw mut i),
        );
        std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::operator_inc_6(
            LvalueRef::bind(&raw mut j),
        );
    }
    return {
        temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &i;
            temporary!(__tmp_6 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_31(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = &j;
            temporary!(__tmp_7 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        })
    };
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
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
    pub unsafe fn constructor_2_4(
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
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(i32, libc::c_char)>>) {
        let args = (args.as_ptr() as *const (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, libc::c_char)>) {
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((0 as libc::c_char));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, libc::c_char),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__char__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__char__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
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
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
    }
}
pub unsafe fn __cpp2rust_tree_next_33(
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
pub unsafe fn __cpp2rust_tree_previous_34(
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
pub unsafe fn __cpp2rust_tree_replace_35(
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
pub unsafe fn __cpp2rust_tree_rotate_left_36(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_35(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_37(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_35(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_38(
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
                __cpp2rust_tree_rotate_left_36(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_37(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_37(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_36(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_39(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_40(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if ((link) == ((*header).left)) {
        (*header).left = if (((*header).left) == ((*header).right)) {
            header
        } else {
            __cpp2rust_tree_next_33(link)
        };
        if (((*header).left) == (header)) {
            (*header).right = header;
        }
    } else if ((link) == ((*header).right)) {
        (*header).right = __cpp2rust_tree_previous_34(link);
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
        __cpp2rust_tree_replace_35(header, link, child);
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
            __cpp2rust_tree_replace_35(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_35(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_39((child).cast_const()))
    {
        if ((child) == ((*parent).left)) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_36(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_39(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_39(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_39(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_37(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_36(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_37(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_39(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_39(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_39(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_36(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_37(header, parent);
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
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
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
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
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
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, libc::c_char)> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__char__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, libc::c_char) {
        let this = (this.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
            .value as *mut (i32, libc::c_char));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        (*this).__link_ = __cpp2rust_tree_previous_34((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *mut (i32, libc::c_char);
    type Reference = LvalueRef<(i32, libc::c_char)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, libc::c_char);
    type Pointer = *const (i32, libc::c_char);
    type Reference = LvalueRef<Const<(i32, libc::c_char)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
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
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
            .value as *mut (Vec<libc::c_char>, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_33((*this).__link_);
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
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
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
pub unsafe fn operator_eq_41(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_42(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_31(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_43(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_44(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_30(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_45(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_46(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_greater_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, i32)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(i32, i32)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_greater_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (i32, i32)  = (( * values ) ).begin() ; let _last: *const (i32, i32)  = (( * values ) ).end() ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::insert_42_const_struct_std_pair_const_int__int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , value: RvalueRef<(i32, i32) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let value = (value.as_ptr() as *mut (i32, i32) ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , _node , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_33 ( position . __link_ , ) ;
;
;
( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , _node , ) } ) ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); if { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; temporary!(__tmp_8 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_43 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ) && ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & last ; temporary!(__tmp_9 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_43 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_9 ) , ) } ) ) } { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = & first ; operator_ne_30 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { { temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_10, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_10, LvalueRef::bind(temporary!(__tmp_11 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::erase_46 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); object!(range, ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) ), |range| std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::equal_range_62 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
( { let _first: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::erase_47 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__find_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__upper_bound_80_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_62 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, std___cpp2rust_tree_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ), (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::upper_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_tree_erase_40 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_12 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_44 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) } ) } { 'for_body: { { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_13 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_34 ( parent , ) ;
} return if std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_38 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_14, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_14 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_int__int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, i32) , mut last : *const (i32, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _args_2: *mut i32  = args_1 ; let _args_3: *mut i32  = args_2 ; __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( _args_2 ) , RvalueRef ::bind ( _args_3 ) , ) } ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_greater_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: Magnitude,
    allocator_: CxxAllocator<(i32, libc::c_char)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<Magnitude >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn rbegin_24 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); if ( { let _a: *const CxxAllocator<(i32, libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = & position ; temporary!(__tmp_16 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_45 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) } ) } { 'for_body: { { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_17 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__new_75_struct_std_pair_const_int__char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, libc::c_char) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__char__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = Magnitude :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , ( * key ) , ( * ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_34 ( parent , ) ;
} return if Magnitude :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , ( * ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ( * key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( Magnitude :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , ( * ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ( * ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_38 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); { return { temporary!(__tmp_18: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_18, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_18 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__new_75_const_struct_std_pair_const_int__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__char__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, libc::c_char) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let args = (args.as_ptr() as *const (i32, libc::c_char) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, libc::c_char) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let args = (args.as_ptr() as *mut (i32, libc::c_char) ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( Magnitude :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , ( * ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ( * key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, i32)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_19: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_19 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_19 ) , ) } ) } { 'for_body: { { temporary!(__tmp_20: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_20 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_34 ( parent , ) ;
} return if std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_38 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); { return { temporary!(__tmp_21: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_21, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_21 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_22: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_22 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } pub unsafe fn find_64_chararr2arr_struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Self> , key : *const [ libc::c_char ; 2] , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_81_chararr2arr ( LvalueRef::bind(( this ) .cast_const() ) , key , ) ) ;
__v } ;
} pub unsafe fn count_66_chararr2arr_struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__count_82_chararr2arr ( LvalueRef::bind(this ) , key , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __lower_bound_79_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_char__ref_arr2arr ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , key , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_80_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_void_ :: operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , key , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_chararr2arr ( LvalueRef::bind(this ) , key , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_void_ :: operator_call_1_const_char__ref_arr2arr_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , key , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} unsafe fn __count_82_chararr2arr ( this: LvalueRef<Const<Self>> , key : *const [ libc::c_char ; 2] , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut last : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__upper_bound_80_chararr2arr ( LvalueRef::bind(this ) , key , ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_chararr2arr ( LvalueRef::bind(this ) , key , ) ;
;
;
'loop_: while ( ( link ) != ( last ) ) { 'for_body: { count .prefix_inc() ;
} link = __cpp2rust_tree_next_33 ( link , ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__std_greater_int___value_compare {
    compare_: std_greater_int_,
}
impl std_map_int__int__std_greater_int___value_compare {
    pub unsafe fn constructor_1(this: *mut Self, mut compare: std_greater_int_) {
        (&raw mut (*this).compare_).write(compare);
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i32)>>,
        b: LvalueRef<Const<(i32, i32)>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_map_int__int__std_greater_int___value_compare);
        let a = (a.as_ptr() as *const (i32, i32));
        let b = (b.as_ptr() as *const (i32, i32));
        return ({
            let _a: *const i32 = &(*a).0;
            let _b: *const i32 = &(*b).0;
            std_greater_int_::operator_call(
                LvalueRef::bind(&raw const (*this).compare_),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ) } }
impl Downcast<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_ ) -> *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn value_comp(
        this: LvalueRef<Const<Self>>,
    ) -> std_map_int__int__std_greater_int___value_compare {
        let this = (this.as_ptr()
            as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        return {
            let mut __v: std_map_int__int__std_greater_int___value_compare =
                ZeroInitialization::zero_init();
            std_map_int__int__std_greater_int___value_compare::constructor_1(
                &raw mut __v,
                (*this).__base.compare_,
            );
            __v
        };
    }
    pub unsafe fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_23: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_23, std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_23 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *const i32);
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_24: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
                    &position;
                temporary!(__tmp_24 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_24))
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
            Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, i32)>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(i32, i32)>);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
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
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _key: *mut i32 = key;
            let _args: *mut i32 = value;
            std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( _key ) , RvalueRef ::bind ( _args ) , )
        });
        return;
    }
    pub unsafe fn try_emplace_9_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_int_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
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
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn insert_or_assign_11_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let value = (value.as_ptr() as *mut i32);
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_25: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
                    &position;
                temporary!(__tmp_25 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_ne_44(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_25))
            })
        } {
            (*std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const position),
            ))
            .1 = (*value);
            __return.write(((position), (false)));
            return;
        }
        std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::emplace_7_int_int_0 ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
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
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_26: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_26 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_26 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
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
            as *mut std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_27: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_27 = <std___cpp2rust_mapped >::default() ); let _args_1: *mut i32  = key ; let _args_2: *mut i32  = args ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_27 ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__char__Magnitude__value_compare {
    compare_: Magnitude,
}
impl std_map_int__char__Magnitude__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_> for std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ { unsafe fn upcast(__p: *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ) } }
impl Downcast<std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___> for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_ ) -> *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___  { (derived_ptr!(__p, std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___, __base) as *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ ) } }
impl std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn operator_index_4(
        this: LvalueRef<Self>,
        key: RvalueRef<i32>,
    ) -> LvalueRef<libc::c_char> {
        let this = (this.as_ptr()
            as *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        return LvalueRef::bind({
            temporary!(__tmp_28: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_28, std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_28 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___);
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___);
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr()
            as *mut std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___);
        let key = (key.as_ptr() as *mut i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_29: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = ( { temporary!(__tmp_29 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_29 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___int__std_less_void___value_compare {
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___int__std_less_void___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_> for std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ) } }
impl Downcast<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ ) -> *mut std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___  { (derived_ptr!(__p, std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___, __base) as *mut std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ ) } }
impl std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} }
pub unsafe fn operator_eq_47(
    a: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
    b: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let b = (b.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    return ( ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ) == ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ) ) ) && ( __cpp2rust_equal_29 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_ne_48(
    a: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
    b: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let b = (b.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    return !({
        let _a: *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___  = a ;
        operator_eq_47(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_49(
    a: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
    b: LvalueRef<
        Const<std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    let b = (b.as_ptr()
        as *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___);
    return __cpp2rust_less_32(LvalueRef::bind(a), LvalueRef::bind(b));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Magnitude {
    __empty: u8,
}
impl Magnitude {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = (this.as_ptr() as *const Magnitude);
        return ((if ((a) < (0)) { -a } else { a }) < (if ((b) < (0)) { -b } else { b }));
    }
}
pub unsafe fn greater_50() {
    object!(
        m,
        (std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___),
        |m| {
            temporary!(__tmp_31: [ (i32, i32) ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_30: CxxInitializerList<(i32, i32)> = ZeroInitialization::zero_init());
            std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_30 = CxxInitializerList::new(((temporary!(__tmp_31 = [ ((1 ), (1 )) , ((5 ), (5 )) , ((3 ), (3 )) , ] )  as *const (i32, i32) )), 3) )) )
        }
    );
    {
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_32 = 4 ); std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_32 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 4
    };
    {
        temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_33 = 1);
            std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::at_5(
                LvalueRef::bind(&raw mut m),
                LvalueRef::bind(&mut __tmp_33),
            )
        })
        .as_ptr() as *mut i32)) = 9
    };
    let mut digits: i32 = 0;
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
                &__begin1;
            operator_ne_44(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let entry : *const (i32, i32) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                digits = (((digits) * (10)) + ((*entry).0));
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        assert!((( ( ( digits ) == ( 5431 ) ) ) && ( ( ( ( * ((( { temporary!(__tmp_34 = 1 ); std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_34 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 9 ) ) ) && ( ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 4_usize ) ) ) ))
    };
    {
        temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_35: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_37: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_35 = ( { temporary!(__tmp_36 = 2 ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_36 ) , ) } ) ) ) ) ) , ) ) ).0 ) == ( 1 ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_37 = ( { temporary!(__tmp_38 = 5 ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::upper_bound_60 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_38 ) , ) } ) ) ) ) ) , ) ) ).0 ) == ( 4 ) ) ) ))
    };
    {
        temporary!(__tmp_40: (i32, i32) = ZeroInitialization::zero_init());
        temporary!(__tmp_39: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_41: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
        assert!((( ! ( ((*temporary!(__tmp_39, ( { temporary!(__tmp_40 = ((3 ), (0 )) ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::insert_38 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_39 , RvalueRef ::bind ( & mut __tmp_40 ) , ) } ) ) ) ).1 ) ) && ( ! ( ((*temporary!(__tmp_41, ( { temporary!(__tmp_42 = 3 ); temporary!(__tmp_43 = 0 ); std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::try_emplace_9_int ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_41 , RvalueRef ::bind ( & mut __tmp_42 ) , RvalueRef ::bind ( & mut __tmp_43 ) , ) } ) ) ) ).1 ) ) ))
    };
    {
        temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_44: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        assert!((( ! ( ((*temporary!(__tmp_44, ( { temporary!(__tmp_45 = 3 ); temporary!(__tmp_46 = 7 ); std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::insert_or_assign_11_int ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_44 , RvalueRef ::bind ( & mut __tmp_45 ) , RvalueRef ::bind ( & mut __tmp_46 ) , ) } ) ) ) ).1 ) ) && ( ( ( ( * ((( { temporary!(__tmp_47 = 3 ); std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_47 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) == ( 7 ) ) ) ))
    };
    object!(
        copy,
        std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::constructor_3(
            LvalueRef::bind(&m)
        )
    );
    assert!(
        (({
            let _a: *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___  = & copy ;
            operator_eq_47(LvalueRef::bind(_a), LvalueRef::bind(&m))
        }) && (!({
            let _a: *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___  = & copy ;
            operator_lt_49(LvalueRef::bind(_a), LvalueRef::bind(&m))
        })))
    );
    {
        temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_48 = 5);
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::erase_48 ( LvalueRef::bind(&raw mut copy . __base ) , LvalueRef ::bind ( & mut __tmp_48 ) , )
        })
    };
    {
        temporary!(__tmp_49: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!((( ( { let _a: *const std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___  = & copy ; operator_ne_48 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & m ) , ) } ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_49 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut copy . __base ) , ) ) ) ) ) , ) ) ).0 ) == ( 4 ) ) ) ))
    };
    {
        temporary!(__tmp_50: std_map_int__int__std_greater_int___value_compare = ZeroInitialization::zero_init());
        temporary!(__tmp_51: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                let __object = & ( * (temporary!(__tmp_50 = std_map_int__int__std_greater_int___std_allocator_std_pair_const_int__int___::value_comp ( LvalueRef::bind(&raw const m ) , ) ) ) ) ;
                let _a: *const (i32, i32)  = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_51 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                let _b: *const (i32, i32)  = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_52 = ( { temporary!(__tmp_53 = 1 ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_greater_int___std_allocator_std_pair_const_int__int____true_::find_54 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_53 ) , ) } ) ) ) ) ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                std_map_int__int__std_greater_int___value_compare::operator_call(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            })
        )
    };
}
pub unsafe fn equivalent_keys_51() {
    object!(
        m,
        std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___::constructor_1()
    );
    {
        temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_54 = - 3_i32 ); std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_54 ) , ) } ) ).as_ptr() as *mut libc::c_char ) ) = ( 'a' as libc::c_char )
    };
    {
        temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_55 = 2 ); std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_55 ) , ) } ) ).as_ptr() as *mut libc::c_char ) ) = ( 'b' as libc::c_char )
    };
    {
        temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_56 = 3 ); std_map_int__char__Magnitude__std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_56 ) , ) } ) ).as_ptr() as *mut libc::c_char ) ) = ( 'c' as libc::c_char )
    };
    {
        temporary!(__tmp_57: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::size ( LvalueRef::bind(&raw const m . __base ) , ) ) == ( 2_usize ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ) ).0 ) == ( 2 ) ) ) ))
    };
    {
        temporary!(__tmp_58: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ = ZeroInitialization::zero_init());
        assert!((( ( ( (( * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_58 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::rbegin_24 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ) ).0 ) == ( - 3_i32 ) ) ) && ( ( ( ( ( (( * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_59 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___Magnitude__std_allocator_std_pair_const_int__char____true_::rbegin_24 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ) ).1 ) as i32 ) ) == ( ( ( 'c' as libc::c_char ) as i32 ) ) ) ) ))
    };
}
pub unsafe fn transparent_52() {
    object!(m, (std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ ), |m| { temporary!(__tmp_61: [ (Vec<libc::c_char>, i32) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_60: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_60 = CxxInitializerList::new(((temporary!(__tmp_61 = [ ((std::slice::from_raw_parts((c"b" .as_ptr() ), (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (2 )) , ((std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (1 )) , ] )  as *const (Vec<libc::c_char>, i32) )), 2) )) )  });
    {
        temporary!(__tmp_62: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        assert!((( ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::count_66_chararr2arr_struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(&raw const m . __base ) , & std::mem::transmute(*b"a\0") , ) ) == ( 1_usize ) ) ) && ( ( ( (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_62 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::find_64_chararr2arr_struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(&raw mut m . __base ) , & std::mem::transmute(*b"b\0") , ) ) ) ) ) , ) ) ).1 ) == ( 2 ) ) ) ))
    };
    {
        temporary!(__tmp_63: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_63 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::find_64_chararr2arr_struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(&raw mut m . __base ) , & std::mem::transmute(*b"c\0") , ) );
                temporary!(__tmp_64 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_eq_41(
                    LvalueRef::bind(&mut __tmp_63),
                    LvalueRef::bind(&mut __tmp_64),
                )
            })
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    greater_50();
    equivalent_keys_51();
    transparent_52();
    return 0;
}
pub unsafe fn basic_string_operator_Less_1(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    mut b: *const libc::c_char,
) -> bool {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    return (((*a).compare_chars(&::std::slice::from_raw_parts((b), libc::strlen((b))).to_vec())
        as i32)
        < (0));
}
pub unsafe fn basic_string_operator_Less_0(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = (b.as_ptr() as *const Vec<libc::c_char>);
    return ((0)
        < ((*b).compare_chars(&::std::slice::from_raw_parts((a), libc::strlen((a))).to_vec())
            as i32));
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type IndirectionResult = LvalueRef<(i32, libc::c_char)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, libc::c_char)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, libc::c_char))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let a = (a.as_ptr() as *const Self);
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
        let a = (a.as_ptr() as *mut Self);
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
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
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
pub unsafe fn __cpp2rust_init_globals() {}
