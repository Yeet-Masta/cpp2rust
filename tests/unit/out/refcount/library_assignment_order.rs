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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<CxxVector<i32>>) ; type Pointer = Ptr< (Value<i32>, Value<CxxVector<i32>>) > ; type Reference = LvalueRef<(Value<i32>, Value<CxxVector<i32>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<CxxVector<i32>>) ; type Pointer = Ptr< (Value<i32>, Value<CxxVector<i32>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<CxxVector<i32>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
    args: RvalueRef<(Value<i32>, Value<CxxVector<i32>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
    >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____,
    >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_13(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_14(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_15(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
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
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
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
        return { a.read() } < { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___ {}
impl std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___ {
    pub fn key(
        value: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32>>)>>,
    ) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
    >,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_10 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_11 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int______std_pair_const_int__std_vector_int__std_allocator_int_____std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0]);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(96)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(64)]
    pub value: (Value<Vec<i8>>, Value<Vec<i8>>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<CxxVector<i32>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            CxxVector::construct((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()), ());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: (Value<i32>, Value<CxxVector<i32>>),
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_tree_next_29(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_30(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_31(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_34(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_32((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_33((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_33((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_32((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_29 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_29 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<i32>, Value<CxxVector<i32>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<i32>, Value<CxxVector<i32>>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base))) , value)   ;
    }    pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >{
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_29(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_
    {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_29(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<CxxVector<i32>>) ; type Pointer = Ptr< (Value<i32>, Value<CxxVector<i32>>) > ; type Reference = LvalueRef<(Value<i32>, Value<CxxVector<i32>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<CxxVector<i32>>);
    type Pointer = Ptr<(Value<i32>, Value<CxxVector<i32>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<CxxVector<i32>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_29(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_29(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_35(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_37(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_13 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_34 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<CxxVector<i32>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_3 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_36 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__new_77_struct_std_pair_const_int__class_std_vector_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_34 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ =   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_5: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_5,   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_5.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__new_77_const_struct_std_pair_const_int__class_std_vector_int____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__class_std_vector_int____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<CxxVector<i32>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<CxxVector<i32>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_vector_int__std_allocator_int____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_6 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_34 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_8,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ , }
impl std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( *( *temporary!(__tmp_10,   { std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_11 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_vector_int___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_vector_int___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_ , }
impl std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<CxxVector<i32> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_13: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(( *( *temporary!(__tmp_13,   { std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_13.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::__try_emplace_18_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_14: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_14 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_16: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( *( *temporary!(__tmp_16,   { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_16.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_17: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_17 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_38(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_39(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: LvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
thread_local!(
    pub static nullopt_40: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            LvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static trivial__42: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn operator_assign_11(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_int_> {
        let this = this.as_pointer();
        {
            std_optional_int_::reset(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
        }
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_41::value_(field_ptr!(field_ptr!(this, __base), anon_41))).clone(),
        );
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_43: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, anon_41).write({
            let __u: Value<anon_41> =
                Rc::new(RefCell::new(<anon_41 as ZeroInitialization>::zero_init()));
            anon_41::value_(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_41 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_41 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_41: anon_41,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_41).write({
            let __u: Value<anon_41> =
                Rc::new(RefCell::new(<anon_41 as ZeroInitialization>::zero_init()));
            anon_41::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl std_optional_int_ {}
thread_local!(
    pub static n_49: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn next_50() -> i32 {
    return *(*n_49.with(Value::clone).borrow_mut()).prefix_inc();
}
pub fn str_51(__return: Ptr<Vec<i8>>) {
    __return.write(
        i32::format_into(
            { *(*n_49.with(Value::clone).borrow_mut()).prefix_inc() },
            &mut std::fmt::NumBuffer::new(),
        )
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>(),
    );
    return;
}
thread_local!(
    pub static pool_52: Value<CxxVector<Vec<i8>>> = {
        let __static: Value<CxxVector<Vec<i8>>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<Vec<i8>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct(__v.as_pointer(), (6_usize,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                pool_52.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn slot_53() -> LvalueRef<Vec<i8>> {
    printf!(b"[slot%d]", n_49.with(|rc| *rc.borrow()));
    return LvalueRef::bind({
        (*pool_52.with(Value::clone).borrow()).element(n_49.with(|rc| *rc.borrow()) as usize)
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_19, { str_51(__tmp_19.as_pointer(),) }),
            ({ slot_53() }).as_pointer(),
        ) {
            (__tmp_18, __tmp_20) => {
                __tmp_20.write(__tmp_18.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        }
    };
    {
        temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_22, { str_51(__tmp_22.as_pointer(),) }),
            ({ slot_53() }).as_pointer(),
        ) {
            (__tmp_21, __tmp_23) => {
                __tmp_23.with_mut(|__v: &mut Vec<i8>| {
                    __v.append_chars((*__tmp_21.upgrade().deref()).chars())
                });
            }
        }
    };
    printf!(
        b"%s %s\n",
        ({ (*pool_52.with(Value::clone).borrow()).element(1_usize) }).decay(),
        ({ (*pool_52.with(Value::clone).borrow()).element(2_usize) }).decay()
    );
    object!(m, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_25,   { str_51 ( __tmp_25.as_pointer() , ) }   ), (  { let __object = m .as_pointer() ; temporary!(__tmp_27,   { str_51 ( __tmp_27.as_pointer() , ) }   ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_27.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_24, __tmp_26,) => { {__tmp_26 .write( __tmp_24.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
} } }
    };
    {
        temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_29,   { str_51 ( __tmp_29.as_pointer() , ) }   ), (  { let __object = m .as_pointer() ; temporary!(__tmp_31,   { str_51 ( __tmp_31.as_pointer() , ) }   ); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_31.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_28, __tmp_30,) => { {__tmp_30.with_mut(|__v: &mut Vec<i8>| __v.append_chars(( *__tmp_28.upgrade().deref()  ).chars()));} } }
    };
    {
        let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )) ;
        let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   )) ;
        'loop_: while {
            operator_ne_35(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let __decomp_54 : Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                let k: Ptr<Vec<i8>> = {
                    (*__decomp_54.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                };
                let v: Ptr<Vec<i8>> = {
                    (*__decomp_54.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                };
                printf!(b"%s=%s ", k.decay(), v.decay());
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(mv, std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____::constructor_1());
    {
        temporary!(__tmp_34: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_33: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_33 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_34 = Rc::new(RefCell::new(Box::<[_]>::from( [   { next_50 ( ) }   ,   { next_50 ( ) }   , ] ) ))).decay()  , 2) ))), (  { let __object = mv .as_pointer() ; temporary!(__tmp_36 = Rc::new(RefCell::new(  { next_50 ( ) }   ))); std_map_int__std_vector_int__std_allocator_int____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_32, __tmp_35,) => { {CxxVector::assign_list(((__tmp_35 ).clone()).bind_lvalue(), ((__tmp_32 ).clone()).bind_parameter_object());} } }
    };
    {
        let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::begin_18 ( LvalueRef::bind(field_ptr!(mv .as_pointer() , __base) ) , ) }   )) ;
        let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_vector_int__std_allocator_int_____std___cpp2rust_key_of_map_int__std_vector_int__std_allocator_int_____std_less_int___std_allocator_std_pair_const_int__std_vector_int__std_allocator_int______true_::end_21 ( LvalueRef::bind(field_ptr!(mv .as_pointer() , __base) ) , ) }   )) ;
        'loop_: while {
            operator_ne_36(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let __decomp_55 : Ptr< (Value<i32>, Value<CxxVector<i32>>) > = (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                let k: Ptr<i32> = {
                    (*__decomp_55.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                };
                let v: Ptr<CxxVector<i32>> = {
                    (*__decomp_55.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                };
                printf!(
                    b"%d:%d,%d ",
                    k.read(),
                    ({ (*v.upgrade().deref()).element(0_usize) }).read(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).read()
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(
        mut u,
        CxxVector<std_unique_ptr_int__std_default_delete_int__>,
        |u| CxxVector::construct(u, (3_usize,))
    );
    let i: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_37: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_37, {
                make_unique_39(__tmp_37.as_pointer(), LvalueRef::bind(i.as_pointer()))
            });
            assign!(
                *(u).element({ (*i.borrow_mut()).postfix_inc() as usize }) = RvalueRef(__tmp_37)
            )
        }
    };
    {
        let _other: Ptr<std_unique_ptr_int__std_default_delete_int__> = (u).element(0_usize);
        assign!(*(u).element({ (*i.borrow_mut()).postfix_inc() as usize }) = RvalueRef(*_other))
    };
    printf!(
        b"%d %d\n",
        ({
            operator_eq_38(
                LvalueRef::bind((u).element(0_usize)),
                Ptr::<()>::null().to_any(),
            )
        }) as i32,
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                (u).element(1_usize),
            ))
        })
        .as_pointer()
        .read()
    );
    object!(mut o, CxxVector<std_optional_int_>, |o| {
        CxxVector::construct(o, (3_usize,))
    });
    (*i.borrow_mut()) = 0;
    let __rhs = {
        let __v: Value<std_optional_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_optional_int_::constructor_6_1(__v.as_pointer(), LvalueRef::bind(i.as_pointer()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    (o).element({ (*i.borrow_mut()).postfix_inc() as usize })
        .write(__rhs);
    std_optional_int_::operator_assign_11(
        LvalueRef::bind((o).element({ (*i.borrow_mut()).postfix_inc() as usize })),
        nullopt_40.with(|rc| *rc.borrow()),
    );
    printf!(
        b"%d %d\n",
        ({ std_optional_int_::operator_deref_25(LvalueRef::bind((o).element(0_usize)),) })
            .as_pointer()
            .read(),
        ({ std_optional_int_::has_value(LvalueRef::bind((o).element(1_usize)),) }) as i32
    );
    let mut p: Ptr<Vec<i8>> = { (*pool_52.with(Value::clone).borrow()).element(0_usize) };
    {
        temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_39 = Rc::new(RefCell::new(
                    i64::format_into(
                        ((p).clone()
                            - ({ (*pool_52.with(Value::clone).borrow()).element(0_usize) }))
                            as i64,
                        &mut std::fmt::NumBuffer::new()
                    )
                    .bytes()
                    .map(|__b| __b as i8)
                    .chain([0])
                    .collect::<Vec<_>>()
                ))
            ),
            p.postfix_inc(),
        ) {
            (__tmp_38, __tmp_40) => {
                __tmp_40.write(__tmp_38.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        }
    };
    match ({ (*p.upgrade().deref()).clone() }, p.postfix_inc()) {
        (mut __tmp_41, __tmp_42) => {
            __tmp_42.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_41).chars()));
        }
    };
    printf!(
        b"%s|%s\n",
        ({ (*pool_52.with(Value::clone).borrow()).element(0_usize) }).decay(),
        ({ (*pool_52.with(Value::clone).borrow()).element(1_usize) }).decay()
    );
    object!(sz, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_1());
    {
        temporary!(__tmp_43: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ({
            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::size ( LvalueRef::bind(field_ptr!(sz .as_pointer() , __base) ) , )
        }) as i32;
        (  { temporary!(__tmp_43 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_5 ( LvalueRef::bind(sz .as_pointer() ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , ) }   ).as_pointer() .write( __rhs )
    };
    {
        temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ({
            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::size ( LvalueRef::bind(field_ptr!(sz .as_pointer() , __base) ) , )
        }) as i32;
        (  { temporary!(__tmp_44 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_5 ( LvalueRef::bind(sz .as_pointer() ) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , ) }   ).as_pointer() .write( __rhs )
    };
    {
        temporary!(__tmp_45: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d %d\n" ,  (  { temporary!(__tmp_45 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_5 ( LvalueRef::bind(sz .as_pointer() ) , RvalueRef ::bind ( __tmp_45.as_pointer() ) , ) }   ).as_pointer().read()  ,  (  { temporary!(__tmp_46 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_5 ( LvalueRef::bind(sz .as_pointer() ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , ) }   ).as_pointer().read()  )
    };
    object!(w, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_48 = Rc::new(RefCell::new(u64::format_into(   ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::size ( LvalueRef::bind(field_ptr!(w .as_pointer() , __base) ) , ) } ) as u64    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))), (  { temporary!(__tmp_50 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(w .as_pointer() ) , RvalueRef ::bind ( __tmp_50.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_47, __tmp_49,) => { {__tmp_49 .write( __tmp_47.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
} } }
    };
    {
        temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s\n" ,  (  { temporary!(__tmp_51 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_5 ( LvalueRef::bind(w .as_pointer() ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) }   ).as_pointer() .decay()  )
    };
    0
}
pub fn allocator_allocate_56(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_57(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_58(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_unique_ptr_int__std_default_delete_int__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_59(
    self_: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_optional_int_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_optional_int_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_60(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_61(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_62(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_63(_a0: LvalueRef<Const<CxxAllocator<std_optional_int_>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_64(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(vec![0]);
        __p
    };
}
pub fn allocator_construct_65(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_66(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: Ptr<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p =
            ((object).to_any()).reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>();
        std_unique_ptr_int__std_default_delete_int__::construct_1(__p.clone());
        __p
    };
}
pub fn allocator_construct_67(
    _a0: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut object: Ptr<std_optional_int_>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_optional_int_>();
        std_optional_int_::constructor_1(__p.clone());
        __p
    };
}
pub fn allocator_construct_68(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_69(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_70(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_71(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: Ptr<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(LvalueRef::bind(
            (object).clone(),
        ))
    };
}
pub fn allocator_destroy_72(
    _a0: LvalueRef<CxxAllocator<std_optional_int_>>,
    mut object: Ptr<std_optional_int_>,
) {
    let _a0 = _a0.as_pointer();
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type IndirectionResult = LvalueRef<(Value<i32>, Value<CxxVector<i32>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<i32>, Value<CxxVector<i32>>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<()> for std_unique_ptr_int__std_default_delete_int__ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        std_unique_ptr_int__std_default_delete_int__::construct_1(__return.clone());
    }
}
impl Constructor<()> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        std_optional_int_::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_vector_int__std_allocator_int_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = nullopt_40.with(|_| ());
    let _ = trivial__42.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_43.with(|_| ());
    let _ = n_49.with(|_| ());
    let _ = pool_52.with(|_| ());
}
